# Image of the registry's container gate (scripts/gate/docker-gate.sh).
# Build context: scripts/. The Rust version comes from rust-toolchain.toml and is installed into the image,
# so a gate run never downloads it. The tool pins match scripts/setup-tools.sh.
FROM rust:1-bookworm
ARG RUST_VERSION
ARG TARGETARCH
ARG DENY_VERSION=0.22.3
ARG NEXTEST_VERSION=0.9.154
RUN apt-get update \
  && apt-get install -y --no-install-recommends chromium-headless-shell util-linux postgresql postgresql-client curl ca-certificates git \
  && rm -rf /var/lib/apt/lists/* \
  && rustup toolchain install "$RUST_VERSION" --profile minimal --component rustfmt --component clippy && rustup default "$RUST_VERSION"
RUN set -eu; \
  case "$TARGETARCH" in \
    amd64) deny=x86_64-unknown-linux-musl; deny_sha=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c; \
           nextest=x86_64-unknown-linux-gnu; nextest_sha=4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31 ;; \
    arm64) deny=aarch64-unknown-linux-musl; deny_sha=7058ed596d0c395c793f8b9da2a5f9c1701bcf80988bead0e3774b30fc15b68d; \
           nextest=aarch64-unknown-linux-gnu; nextest_sha=991bd6d0abb41769429936b95e3ae3f925e61a6098cc205d73aca3b1bffabe80 ;; \
    *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
  esac; \
  curl -fsSL --retry 3 -o /tmp/deny.tgz "https://github.com/EmbarkStudios/cargo-deny/releases/download/$DENY_VERSION/cargo-deny-$DENY_VERSION-$deny.tar.gz"; \
  echo "$deny_sha  /tmp/deny.tgz" | sha256sum -c -; \
  tar -xzf /tmp/deny.tgz --strip-components=1 -C /usr/local/bin "cargo-deny-$DENY_VERSION-$deny/cargo-deny"; \
  curl -fsSL --retry 3 -o /tmp/nextest.tgz "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$NEXTEST_VERSION/cargo-nextest-$NEXTEST_VERSION-$nextest.tar.gz"; \
  echo "$nextest_sha  /tmp/nextest.tgz" | sha256sum -c -; \
  tar -xzf /tmp/nextest.tgz -C /usr/local/bin; \
  rm /tmp/deny.tgz /tmp/nextest.tgz
COPY flow-budget-browser /usr/local/bin/flow-budget-browser
RUN chmod 755 /usr/local/bin/flow-budget-browser
