FROM rust:1-bookworm AS builder

WORKDIR /src/server
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/src src

RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/server/target/release/api /usr/local/bin/api

ENV API_BIND_ADDR=0.0.0.0:8787 \
    API_DATABASE_PATH=/data/api.sqlite3 \
    API_ARTIFACTS_DIR=/artifacts \
    API_MANAGER_BASE_URL=http://manager:5790 \
    API_BASE_URL=http://api:8787 \
    AUTH_SERVICE_BASE_URL=http://auth-service:8788

EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/api"]
