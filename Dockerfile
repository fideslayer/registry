FROM rust:1-bookworm AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY migrations migrations
COPY src src

RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/registry /usr/local/bin/registry

ENV API_BIND_ADDR=0.0.0.0:8787 \
    API_DATABASE_PATH=/data/api.sqlite3 \
    API_ARTIFACTS_DIR=/artifacts \
    API_MANAGER_BASE_URL=http://manager:5790 \
    API_BASE_URL=http://api:8787

EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/registry"]
