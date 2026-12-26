#!/usr/bin/env bash
# Tests that scripts/setup.sh and scripts/setup-postgres.sh fail when a service never comes up or no
# browser is on PATH. Docker, sleep and the browsers are stubbed, so no container or browser runs.
set -eu

src="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
failures=0

# stub <dir> <name> <body>: writes an executable script to <dir>/<name>.
stub() {
  mkdir -p "$1"
  printf '#!/bin/bash\n%s\n' "$3" > "$1/$2"
  chmod +x "$1/$2"
}

# check <name> <expected exit: zero|nonzero> <command...>: runs the command and reports the result.
check() {
  name=$1
  expect=$2
  shift 2
  set +e
  out=$("$@" 2>&1)
  code=$?
  set -e
  if [ "$expect" = zero ] && [ "$code" -ne 0 ]; then
    echo "[run ${GITHUB_RUN_ID:-local}] FAIL $name: expected exit 0, got $code: $out"
    failures=$((failures + 1))
  elif [ "$expect" = nonzero ] && [ "$code" -eq 0 ]; then
    echo "[run ${GITHUB_RUN_ID:-local}] FAIL $name: expected a non-zero exit, got 0: $out"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
  LAST_OUT=$out
}

bash_path="$(command -v bash)"
dirname_path="$(command -v dirname)"

# A PostgreSQL that never reports ready: docker runs, but pg_isready in the container always fails.
pg_bin="$tmp/pg-bin"
stub "$pg_bin" docker '
case "$1" in
  inspect) exit 1 ;;
  run) echo fake-container-id ;;
  port) echo "127.0.0.1:55432" ;;
  exec) exit 1 ;;
  logs) echo "fake log line" ;;
  *) exit 0 ;;
esac'
stub "$pg_bin" sleep 'exit 0'

check "setup-postgres fails when PostgreSQL never becomes ready" nonzero \
  env PATH="$pg_bin:/usr/bin:/bin" "$bash_path" "$src/setup-postgres.sh"
case "$LAST_OUT" in
  *"did not become ready"*) echo "ok   setup-postgres names the failure" ;;
  *) echo "[run ${GITHUB_RUN_ID:-local}] FAIL setup-postgres does not name the failure: $LAST_OUT"; failures=$((failures + 1)) ;;
esac

# A repository root holding copies of setup.sh and stubs for its two helper scripts.
root="$tmp/root"
mkdir -p "$root/scripts"
cp "$src/setup.sh" "$root/scripts/setup.sh"
stub "$root/scripts" setup-tools.sh 'exit 0'
stub "$root/scripts" setup-postgres.sh 'echo TEST_DATABASE_URL=postgres://stub'

# PATH holds only dirname, so no browser can be found.
no_browser="$tmp/no-browser"
mkdir -p "$no_browser"
ln -s "$dirname_path" "$no_browser/dirname"

check "setup.sh fails when no browser is on PATH" nonzero \
  env PATH="$no_browser" "$bash_path" "$root/scripts/setup.sh"
case "$LAST_OUT" in
  *"no Chromium-compatible browser"*) echo "ok   setup.sh names the missing browser" ;;
  *) echo "[run ${GITHUB_RUN_ID:-local}] FAIL setup.sh does not name the missing browser: $LAST_OUT"; failures=$((failures + 1)) ;;
esac

# Positive control: with a browser on PATH, setup.sh prints the browser path and exits 0.
with_browser="$tmp/with-browser"
stub "$with_browser" google-chrome 'exit 0'
ln -s "$dirname_path" "$with_browser/dirname"
check "setup.sh succeeds with a browser on PATH" zero \
  env PATH="$with_browser" "$bash_path" "$root/scripts/setup.sh"
case "$LAST_OUT" in
  *"FLOW_BUDGET_CHROMIUM=$with_browser/google-chrome"*) echo "ok   setup.sh prints FLOW_BUDGET_CHROMIUM" ;;
  *) echo "[run ${GITHUB_RUN_ID:-local}] FAIL setup.sh did not print FLOW_BUDGET_CHROMIUM: $LAST_OUT"; failures=$((failures + 1)) ;;
esac

if [ "$failures" -ne 0 ]; then
  echo "[run ${GITHUB_RUN_ID:-local}] $failures check(s) failed"
  exit 1
fi
echo "all setup checks passed"
