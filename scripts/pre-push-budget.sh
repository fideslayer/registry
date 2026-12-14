#!/usr/bin/env bash
# Usage: pre-push-budget.sh <total-seconds> <timings-file>
# Timings file: one "<seconds> <step name>" line per step. Fails above PRE_PUSH_BUDGET_SECONDS (default 600).
set -eu

total=$1
timings=$2
budget="${PRE_PUSH_BUDGET_SECONDS:-600}"

echo "== pre-push time =="
echo "total: ${total}s (budget ${budget}s)"
echo "three slowest steps:"
sort -rn "$timings" | head -3 | sed 's/^/  /'

if [ "$total" -gt "$budget" ]; then
  echo "pre-push took ${total}s, over the ${budget}s budget" >&2
  exit 1
fi
