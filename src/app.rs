//! HTTP API and SQLite storage. History is the only state; plans are derived from it.

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{any, delete, get},
};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use tower_http::services::{ServeDir, ServeFile};

use crate::program::{Plan, Settings, Workout, upcoming};

// shortcut: one connection behind a mutex, fine for a single user; switch to a pool if it ever gets concurrent users.
type Db = Arc<Mutex<Connection>>;
type ApiResult<T> = Result<T, StatusCode>;

#[derive(Serialize)]
pub struct LoggedWorkout {
    id: i64,
    logged_at: String,
    #[serde(flatten)]
    workout: Workout,
}

pub fn open_db(path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS workouts (
            id INTEGER PRIMARY KEY,
            logged_at TEXT NOT NULL DEFAULT (datetime('now')),
            data TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            data TEXT NOT NULL
        );",
    )?;
    Ok(conn)
}

pub fn router(conn: Connection, static_dir: &str) -> Router {
    let spa =
        ServeDir::new(static_dir).fallback(ServeFile::new(format!("{static_dir}/index.html")));
    Router::new()
        .route("/api/upcoming", get(upcoming_plans))
        .route("/api/workouts", get(list).post(create))
        .route("/api/workouts/last", delete(undo_last))
        .route("/api/settings", get(get_settings).put(put_settings))
        .route("/api/{*rest}", any(|| async { StatusCode::NOT_FOUND }))
        .fallback_service(spa)
        .with_state(Arc::new(Mutex::new(conn)))
}

fn internal(e: impl std::fmt::Display) -> StatusCode {
    eprintln!("internal error: {e}");
    StatusCode::INTERNAL_SERVER_ERROR
}

fn history(db: &Db) -> ApiResult<Vec<LoggedWorkout>> {
    let conn = db.lock().map_err(internal)?;
    let mut stmt = conn
        .prepare("SELECT id, logged_at, data FROM workouts ORDER BY id")
        .map_err(internal)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?)))
        .map_err(internal)?;
    rows.map(|row| {
        let (id, logged_at, data) = row.map_err(internal)?;
        let workout = serde_json::from_str(&data).map_err(internal)?;
        Ok(LoggedWorkout {
            id,
            logged_at,
            workout,
        })
    })
    .collect()
}

async fn list(State(db): State<Db>) -> ApiResult<Json<Vec<LoggedWorkout>>> {
    history(&db).map(Json)
}

fn settings(db: &Db) -> ApiResult<Settings> {
    let data: Option<String> = db
        .lock()
        .map_err(internal)?
        .query_row("SELECT data FROM settings WHERE id = 1", [], |r| r.get(0))
        .optional()
        .map_err(internal)?;
    data.map_or(Ok(Settings::default()), |d| {
        serde_json::from_str::<Settings>(&d)
            .map(Settings::with_all_lifts)
            .map_err(internal)
    })
}

async fn upcoming_plans(State(db): State<Db>) -> ApiResult<Json<Vec<Plan>>> {
    let workouts: Vec<Workout> = history(&db)?.into_iter().map(|w| w.workout).collect();
    let days_off: f64 = db
        .lock()
        .map_err(internal)?
        .query_row(
            "SELECT COALESCE(julianday('now') - julianday(MAX(logged_at)), 0) FROM workouts",
            [],
            |r| r.get(0),
        )
        .map_err(internal)?;
    Ok(Json(upcoming(&workouts, &settings(&db)?, 3, days_off)))
}

async fn get_settings(State(db): State<Db>) -> ApiResult<Json<Settings>> {
    settings(&db).map(Json)
}

async fn put_settings(State(db): State<Db>, Json(new): Json<Settings>) -> ApiResult<StatusCode> {
    if !new.is_valid() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let data = serde_json::to_string(&new).map_err(internal)?;
    db.lock()
        .map_err(internal)?
        .execute(
            "INSERT INTO settings (id, data) VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET data = excluded.data",
            [data],
        )
        .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create(State(db): State<Db>, Json(workout): Json<Workout>) -> ApiResult<StatusCode> {
    if !workout.is_valid() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let data = serde_json::to_string(&workout).map_err(internal)?;
    db.lock()
        .map_err(internal)?
        .execute("INSERT INTO workouts (data) VALUES (?1)", [data])
        .map_err(internal)?;
    Ok(StatusCode::CREATED)
}

/// Undo for a mis-logged session; only the latest one, so older history stays intact.
async fn undo_last(State(db): State<Db>) -> ApiResult<StatusCode> {
    let deleted = db
        .lock()
        .map_err(internal)?
        .execute(
            "DELETE FROM workouts WHERE id = (SELECT MAX(id) FROM workouts)",
            [],
        )
        .map_err(internal)?;
    Ok(if deleted == 0 {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::NO_CONTENT
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    fn app() -> Router {
        router(open_db(":memory:").unwrap(), "does-not-exist")
    }

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(body.map_or(Body::empty(), |b| Body::from(b.to_string())))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn logging_a_workout_advances_the_plan() {
        let app = app();
        let (status, plan) = send(&app, "GET", "/api/upcoming", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(plan[0]["day"], "A");
        assert_eq!(
            plan[0]["lifts"][0],
            json!({"lift": "squat", "weight_kg": 20.0, "sets": vec![json!({"weight_kg": 20.0, "reps": 5}); 5]})
        );

        let workout = json!({"day": "A", "lifts": [{"lift": "squat", "weight_kg": 20.0, "reps": [5, 5, 5, 5, 5]}]});
        let (status, _) = send(&app, "POST", "/api/workouts", Some(workout)).await;
        assert_eq!(status, StatusCode::CREATED);

        let (_, plan) = send(&app, "GET", "/api/upcoming", None).await;
        assert_eq!(plan[0]["day"], "B");
        assert_eq!(plan[0]["lifts"][0]["weight_kg"], 22.5);

        let (_, list) = send(&app, "GET", "/api/workouts", None).await;
        assert_eq!(list[0]["day"], "A");
        assert_eq!(list[0]["id"], 1);
    }

    #[tokio::test]
    async fn invalid_workout_is_rejected() {
        let app = app();
        let bad = json!({"day": "A", "lifts": []});
        let (status, _) = send(&app, "POST", "/api/workouts", Some(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let (_, list) = send(&app, "GET", "/api/workouts", None).await;
        assert_eq!(list, json!([]));
    }

    #[tokio::test]
    async fn unknown_api_path_is_404_not_the_spa() {
        // `web/` holds the SPA source index.html, so the fallback would answer 200 without the fix.
        let app = router(open_db(":memory:").unwrap(), "web");
        let (status, _) = send(&app, "GET", "/", None).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = send(&app, "GET", "/api/workout", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn settings_round_trip_and_drive_the_plan() {
        let app = app();
        let (status, mut s) = send(&app, "GET", "/api/settings", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(s["days"], json!([1, 3, 5]));

        s["lifts"]["squat"]["start_kg"] = json!(60.0);
        let (status, _) = send(&app, "PUT", "/api/settings", Some(s.clone())).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, saved) = send(&app, "GET", "/api/settings", None).await;
        assert_eq!(saved, s);
        let (_, plan) = send(&app, "GET", "/api/upcoming", None).await;
        assert_eq!(plan[0]["lifts"][0]["weight_kg"], 60.0);

        s["days"] = json!([]);
        let (status, _) = send(&app, "PUT", "/api/settings", Some(s)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn three_weeks_off_lightens_the_next_workout() {
        let conn = open_db(":memory:").unwrap();
        conn.execute(
            "INSERT INTO workouts (logged_at, data) VALUES (datetime('now', '-22 days'), ?1)",
            [r#"{"day":"A","lifts":[{"lift":"squat","weight_kg":60,"reps":[5,5,5,5,5]}]}"#],
        )
        .unwrap();
        let app = router(conn, "does-not-exist");
        let (_, plan) = send(&app, "GET", "/api/upcoming", None).await;
        assert_eq!(plan[0]["break_deload_pct"], 20);
        assert_eq!(plan[0]["lifts"][0]["weight_kg"], 50.0);
    }

    #[tokio::test]
    async fn undo_removes_only_the_latest_workout() {
        let app = app();
        let (status, _) = send(&app, "DELETE", "/api/workouts/last", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        for day in ["A", "B"] {
            let workout = json!({"day": day, "lifts": [{"lift": "squat", "weight_kg": 20.0, "reps": [5, 5, 5, 5, 5]}]});
            send(&app, "POST", "/api/workouts", Some(workout)).await;
        }
        let (status, _) = send(&app, "DELETE", "/api/workouts/last", None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let (_, list) = send(&app, "GET", "/api/workouts", None).await;
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["day"], "A");
        let (_, plan) = send(&app, "GET", "/api/upcoming", None).await;
        assert_eq!(plan[0]["day"], "B");
    }
}
