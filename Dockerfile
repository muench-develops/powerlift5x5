FROM node:24-slim AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

# CI runs this stage (`docker build --target rust-test .`): the self-hosted runner has no Rust toolchain.
FROM rust:1-slim AS rust-test
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY web/index.html ./web/index.html
RUN rustup component add rustfmt clippy \
    && cargo fmt --check \
    && cargo clippy --all-targets --locked -- -D warnings \
    && cargo test --locked

FROM rust:1-slim AS api
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked && mkdir /data

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=api /app/target/release/powerlift5x5 /usr/local/bin/powerlift5x5
COPY --from=web /web/dist /srv/web
COPY --from=api --chown=65532:65532 /data /data
ENV DB_PATH=/data/powerlift.db STATIC_DIR=/srv/web BIND_ADDR=0.0.0.0:8080
USER 65532:65532
EXPOSE 8080
VOLUME ["/data"]
ENTRYPOINT ["/usr/local/bin/powerlift5x5"]
