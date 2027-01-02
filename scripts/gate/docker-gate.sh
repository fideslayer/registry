#!/bin/sh
# Runs `cargo nextest run --locked` in a Linux container with headless Chromium and a throwaway
# PostgreSQL 16, so any host with Docker gives the same result as CI. Extra arguments go to nextest.
# The image is built once per toolchain and Dockerfile and then reused; the cargo registry and the
# target folder live in named volumes, so a warm run only compiles what changed.
# Set CARGO_BUILD_JOBS (default 2) to use more cores on a host with more memory. GATE_TARGET_VOLUME and
# GATE_CARGO_VOLUME name other Docker volumes for the build output and the cargo registry.
# CARGO_INCREMENTAL=0 keeps incremental data out of the shared target volume. It is set because
# incremental data grew to 11 GB and filled the Docker disk on one host. The flag does not shrink a
# volume that already holds such data: remove it with
# `docker volume rm ${GATE_TARGET_VOLUME:-registry-gate-target}` (when no gate run is using it) to
# reclaim the space; the next run then rebuilds the target folder.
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
host=$(uname -n)
# Remove what a gate on this host left behind when its process was killed before it could clean up.
# Only when ps can see this script: a missing or blind ps would make a live gate look dead.
if ps -p $$ >/dev/null 2>&1; then
for old in $(docker ps -a --filter "label=registry-gate.host=$host" --format '{{.Label "registry-gate.id"}}'; \
  docker network ls --filter "label=registry-gate.host=$host" --format '{{.Label "registry-gate.id"}}'); do
  ps -p "${old##*-}" >/dev/null 2>&1 || {
    docker rm -f "$old-pg" "$old-test" >/dev/null 2>&1 || true
    docker network rm "$old" >/dev/null 2>&1 || true
  }
done
fi
id=registry-gate-$$
labels="--label registry-gate.host=$host --label registry-gate.id=$id"
cleanup() {
  docker rm -f "$id-test" "$id-pg" >/dev/null 2>&1 || true
  docker network rm "$id" >/dev/null 2>&1 || true
  # The container runs as root, so on Linux give its files in the checkout back to the caller.
  # The host-side find skips rootless Docker, where those files already belong to the caller.
  if [ "$(uname -s)" = Linux ] && [ "$(id -u)" != 0 ] && [ -n "$(find "$root" -user 0 -print 2>/dev/null)" ]; then
    docker run --rm -v "$root":/work "$image" find /work -user 0 -exec chown -h "$(id -u):$(id -g)" {} + || true
  fi
}
trap cleanup EXIT
# Some shells, such as dash, skip the EXIT trap on a signal unless the signal has a trap of its own.
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
docker network create $labels "$id" >/dev/null
docker run -d --rm --name "$id-pg" $labels --network "$id" --tmpfs /var/lib/postgresql/data \
  -e POSTGRES_HOST_AUTH_METHOD=trust postgres:16-alpine -c max_connections=1000 -c fsync=off >/dev/null
# Over TCP: the image's first server (initdb) listens on the socket only, so a socket check can pass before
# the server that the tests reach over the network is up.
ready=
for _ in $(seq 1 60); do
  if docker exec "$id-pg" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1; then ready=1; break; fi
  sleep 1
done
[ -n "$ready" ] || { echo "PostgreSQL did not accept TCP connections within 60 seconds" >&2; exit 1; }
# In the background with `wait`, so that a signal stops the script at once and not after the tests.
docker run --rm --name "$id-test" $labels --network "$id" -v "$root":/work -w /work \
  -v "${GATE_TARGET_VOLUME:-registry-gate-target}":/work/target -v "${GATE_CARGO_VOLUME:-registry-gate-cargo}":/usr/local/cargo/registry \
  -e TEST_DATABASE_URL="postgres://postgres@$id-pg:5432/postgres" \
  -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 -e CARGO_INCREMENTAL=0 \
  -e FLOW_BUDGET_CHROMIUM=/usr/local/bin/flow-budget-browser \
  "$image" cargo nextest run --locked "$@" &
wait $!
