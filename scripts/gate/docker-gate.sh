#!/bin/sh
# Runs `cargo nextest run --locked` in a Linux container with headless Chromium and a throwaway
# PostgreSQL 16, so any host with Docker gives the same result as CI. Extra arguments go to nextest.
# The image is built once per toolchain and Dockerfile and then reused; the cargo registry and the
# target folder live in named volumes, so a warm run only compiles what changed.
# Set CARGO_BUILD_JOBS (default 2) to use more cores on a host with more memory. GATE_TARGET_VOLUME and
# GATE_CARGO_VOLUME name other Docker volumes for the build output and the cargo registry.
# CARGO_INCREMENTAL=0 keeps incremental data out of the shared target volume.
set -eu
export PATH=/usr/local/bin:/opt/homebrew/bin:$PATH
root=$(cd "$(dirname "$0")/../.." && pwd)
channel=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$root/rust-toolchain.toml")
[ -n "$channel" ] || { echo "no channel in rust-toolchain.toml" >&2; exit 2; }
if command -v sha256sum >/dev/null 2>&1; then sum=sha256sum; else sum="shasum -a 256"; fi
key=$(cat "$root/scripts/gate/Dockerfile" "$root/scripts/flow-budget-browser" | $sum | cut -c1-12)
image="registry-gate:$channel-$key"
if ! docker image inspect "$image" >/dev/null 2>&1; then
  docker build -q -t "$image" --build-arg "RUST_VERSION=$channel" -f "$root/scripts/gate/Dockerfile" "$root/scripts" >/dev/null
fi
id=registry-gate-$$
cleanup() {
  docker rm -f "$id-pg" >/dev/null 2>&1 || true
  docker network rm "$id" >/dev/null 2>&1 || true
}
# A signal exits the script, so the EXIT trap runs on every path (sh does not promise an EXIT trap on a signal).
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
docker network create "$id" >/dev/null
docker run -d --rm --name "$id-pg" --network "$id" --tmpfs /var/lib/postgresql/data \
  -e POSTGRES_HOST_AUTH_METHOD=trust postgres:16-alpine -c max_connections=1000 -c fsync=off >/dev/null
# Over TCP: the image's first server (initdb) listens on the socket only, so a socket check can pass before
# the server that the tests reach over the network is up.
ready=
for _ in $(seq 1 60); do
  if docker exec "$id-pg" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1; then ready=1; break; fi
  sleep 1
done
[ -n "$ready" ] || { echo "PostgreSQL did not accept TCP connections within 60 seconds" >&2; exit 1; }
docker run --rm --network "$id" -v "$root":/work -w /work \
  -v "${GATE_TARGET_VOLUME:-registry-gate-target}":/work/target -v "${GATE_CARGO_VOLUME:-registry-gate-cargo}":/usr/local/cargo/registry \
  -e TEST_DATABASE_URL="postgres://postgres@$id-pg:5432/postgres" \
  -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 -e CARGO_INCREMENTAL=0 \
  -e FLOW_BUDGET_CHROMIUM=/usr/local/bin/flow-budget-browser \
  "$image" cargo nextest run --locked "$@"
