#!/usr/bin/env bash
# Sets up what dev, test and verify need. Idempotent and non-interactive; holds no secrets.
# Tool output goes to stderr. stdout is KEY=value lines for callers to load into their environment.
set -eu
cd "$(dirname "$0")/.."

scripts/setup-tools.sh >&2
scripts/setup-postgres.sh

found=
for browser in google-chrome chromium chromium-browser; do
  if command -v "$browser" >/dev/null 2>&1; then
    echo "FLOW_BUDGET_CHROMIUM=$(command -v "$browser")"
    found=1
    break
  fi
done
mac_chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
if [ -z "$found" ] && [ -x "$mac_chrome" ]; then
  echo "FLOW_BUDGET_CHROMIUM=$mac_chrome"
fi
