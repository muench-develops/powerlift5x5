use powerlift5x5::app::{open_db, router};

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

#[tokio::main]
async fn main() {
    let db = open_db(&env_or("DB_PATH", "powerlift.db")).expect("open database");
    let app = router(db, &env_or("STATIC_DIR", "web/dist"));
    let addr = env_or("BIND_ADDR", "0.0.0.0:8080");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind address");
    println!("listening on {addr}");
    axum::serve(listener, app).await.expect("server error");
}
