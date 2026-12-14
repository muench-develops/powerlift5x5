# powerlift5x5

Mobile-first 5x5 workout webapp: log sets, get the next workout with automatic weight progression.
Rust (axum + SQLite) backend serving a Svelte SPA, shipped as one Docker image.

## Program rules

- Workout A: squat, bench press, barbell row, 5x5. Workout B: squat, overhead press 5x5, deadlift 1x5. A and B alternate.
- All reps hit: +2.5 kg next time (deadlift +5 kg). Start: empty 20 kg bar, deadlift 40 kg.
- Missed reps: same weight again. Three failed sessions in a row: deload 10 %, rounded down to 2.5 kg.

Madcow 5×5 (pick it under Einstellungen): A/B/C per week with sets ramping in 12.5 % steps to the top set.
A: squat, bench, row 5×5 ramp. B: squat 4×5 (light), incline bench and deadlift 4×5 ramp. C: squat, bench, row
4×5 ramp, a triple at top + increment, a back-off 8. Squat/bench/row go up after a full Friday, incline/deadlift
after a full Wednesday; two missed weeks in a row deload 10 %. Switching programs starts from the start weights.

The plan is derived from the logged history (`src/program.rs`); the database stores only completed workouts.

## Develop

```sh
cargo test
cargo run              # API on :8080, serves web/dist
cd web && npm ci && npm run dev   # SPA on :5173, proxies /api to :8080
```

## Deploy (home server)

CI publishes `ghcr.io/muench-develops/powerlift5x5:latest` on every push to `main`.

```sh
docker login ghcr.io   # PAT with read:packages, the repo is private
docker compose pull && docker compose up -d
```

Data lives in the `data` volume (`/data/powerlift.db`). The `backup` service writes a daily copy to
`./backups/powerlift-YYYY-MM-DD.db` next to the compose file and keeps 30 days; include that folder in
your server backup. Restore: stop the app, copy a backup over `/data/powerlift.db`, start again. There is no login: keep the port on your LAN
or put it behind a reverse proxy with authentication.

## Workflow

- Private repo (muench-develops). Work on feature branches, open PRs; never push to main; no merge without Justin's approval.
- CI: MegaLinter, Trivy (fs + image), editorconfig-checker, Rust and web tests, Docker smoke test. All must be green.
