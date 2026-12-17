#!/usr/bin/env bash
# Starts the throwaway PostgreSQL the test suite uses and prints its TEST_DATABASE_URL.
# REGISTRY_TEST_PG_NAME names the container (default registry-test-pg).
set -eu

name="${REGISTRY_TEST_PG_NAME:-registry-test-pg}"
if ! docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null | grep -q true; then
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --rm --name "$name" --tmpfs /var/lib/postgresql/data \
    -e POSTGRES_HOST_AUTH_METHOD=trust -p 127.0.0.1::5432 postgres:16-alpine \
    -c max_connections=1000 -c fsync=off >&2
fi
port=$(docker port "$name" 5432/tcp | head -n1 | sed 's/.*://')
for _ in $(seq 1 60); do
  docker exec "$name" pg_isready -U postgres >/dev/null 2>&1 && break
  sleep 1
done
echo "TEST_DATABASE_URL=postgres://postgres@127.0.0.1:$port/postgres"
