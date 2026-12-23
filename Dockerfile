FROM rust:1.100.0-bookworm AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY migrations migrations
COPY src src
COPY assets assets

RUN cargo build --release --locked

FROM debian:bookworm-20261218-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl chromium-headless-shell util-linux \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/registry /usr/local/bin/registry
COPY --chmod=755 scripts/flow-budget-browser /usr/local/bin/flow-budget-browser
COPY assets/flow-fonts /usr/local/share/flow-fonts

ENV API_BIND_ADDR=0.0.0.0:8787 \
    API_ARTIFACTS_DIR=/artifacts \
    API_MANAGER_BASE_URL=http://manager:5790 \
    API_BASE_URL=http://api:8787

EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/registry"]
