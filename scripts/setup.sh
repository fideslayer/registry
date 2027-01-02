#!/usr/bin/env bash
# Sets up what dev, test and verify need. Idempotent and non-interactive; holds no secrets.
# Tool output goes to stderr. stdout is KEY=value lines for callers to load into their environment.
set -eu
cd "$(dirname "$0")/.."

scripts/setup-tools.sh >&2
scripts/setup-postgres.sh

browser=
for name in google-chrome chromium chromium-browser; do
  if command -v "$name" >/dev/null 2>&1; then
    browser=$(command -v "$name")
    break
  fi
done
if [ -z "$browser" ]; then
  echo "[run ${GITHUB_RUN_ID:-local}] no Chromium-compatible browser on PATH (tried google-chrome, chromium, chromium-browser); the flow layout tests need one" >&2
  exit 1
fi
echo "FLOW_BUDGET_CHROMIUM=$browser"
