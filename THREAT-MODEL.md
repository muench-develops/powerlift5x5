# Threat model: powerlift5x5
<!-- threat-model-format: 1 -->

## System

Single-user 5x5 workout logger. One Docker container: a Rust (axum) HTTP server with an SQLite file
in `/data`, serving a Svelte SPA and a JSON API on port 8080. Self-hosted on the owner's home server,
LAN only or behind a reverse proxy that authenticates (assumed). No login in the app itself.
Tests (`#[cfg(test)]`, `web/src/*.test.ts`) and CI files do not ship in the image.

## Principals

- P1 LAN client / browser: anyone who reaches port 8080. Controls: HTTP method, path, headers, JSON body. Trusted for: reading and adding workouts, undoing the latest one, and changing settings (no auth by design, assumed).
- P2 Operator: runs the container. Controls: env vars `DB_PATH`, `STATIC_DIR`, `BIND_ADDR`, the `/data` volume. Trusted for: everything.
- P3 CI on `main`: builds and publishes the image to GHCR. Controls: the published image. Trusted for: release.

## Assets

- A1 Workout history in `/data/powerlift.db`: losing or corrupting it loses training progress.
- A2 Host the container runs on: escape or file read beyond `STATIC_DIR` would expose it.
- A3 Published image: a tampered image runs on the home server.

## Wanted

- W1 Reading files outside `STATIC_DIR` through the static file fallback. Where: S1. Why: exposes the host (A2).
- W2 SQL injection or a request that corrupts or deletes stored history. Where: S1. Why: A1 is the only data.
- W3 A request that crashes the server or makes stored data unreadable (bad JSON persisted). Where: S1. Why: A1 (assumed).
- W4 CI publishing an image from an untrusted branch or fork. Where: S2. Why: A3 (assumed).

## Not wanted

## Validation

- V1 A finding names the HTTP request, the handler in `src/app.rs`, and the path to the sink.
- V2 Check with `cargo test`; API tests live in `src/app.rs` `mod tests`.

## Surfaces

### S1 HTTP API and static files

- paths: `src/**`, `web/src/**`
- reached by: P1
- input: request path, JSON body of `POST /api/workouts` and `PUT /api/settings`, `DELETE /api/workouts/last`
- invariants:
  - I1 Every stored workout passes `Workout::is_valid` before insert. Enforced: `src/app.rs` `create`, `src/program.rs` `Workout::is_valid`.
  - I2 SQL uses bound parameters only. Enforced: `src/app.rs` `create`, `history`, `put_settings`.
  - I6 Stored settings pass `Settings::is_valid` before write. Enforced: `src/app.rs` `put_settings`, `src/program.rs` `Settings::is_valid`.
  - I3 Static files are served only from `STATIC_DIR`. Enforced: `src/app.rs` `router` (tower-http `ServeDir`).
- sinks: SQLite insert and delete of the latest workout row, upsert of the single settings row, file reads under `STATIC_DIR`

### S2 Build and release

- paths: `.github/**`, `Dockerfile`, `docker-compose.yml`, `.dockerignore`
- reached by: P3
- input: repository contents
- invariants:
  - I4 The image is pushed only on `push` to `main`. Enforced: `.github/workflows/ci.yml` job `image`.
  - I5 The container runs as non-root. Enforced: `Dockerfile` `USER 65532:65532`.
- sinks: GHCR push

## Global invariants

- G1 The app deletes at most the latest workout (undo of a mis-logged session); older history is never deleted or changed. Enforced: `src/app.rs` `undo_last`.
