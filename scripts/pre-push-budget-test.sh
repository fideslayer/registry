#!/usr/bin/env bash
# Tests pre-push-budget.sh: passes below the budget, fails above it.
set -eu

script="$(cd "$(dirname "$0")" && pwd)/pre-push-budget.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
printf '5 a\n3 b\n1 c\n' > "$tmp/timings"
failures=0

# expect <want-exit> <name> <cmd...>: runs the command and compares its exit code.
expect() {
  want=$1
  name=$2
  shift 2
  set +e
  "$@" >/dev/null 2>&1
  got=$?
  set -e
  if [ "$got" -ne "$want" ]; then
    echo "FAIL $name: want exit $want, got $got"
    failures=$((failures + 1))
  fi
}

expect 0 "default budget passes at 600s" env -u PRE_PUSH_BUDGET_SECONDS "$script" 600 "$tmp/timings"
expect 1 "default budget fails at 601s" env -u PRE_PUSH_BUDGET_SECONDS "$script" 601 "$tmp/timings"
expect 0 "lowered budget passes below limit" env PRE_PUSH_BUDGET_SECONDS=5 "$script" 4 "$tmp/timings"
expect 1 "lowered budget fails above limit" env PRE_PUSH_BUDGET_SECONDS=5 "$script" 6 "$tmp/timings"

if [ "$failures" -ne 0 ]; then
  exit 1
fi
echo "pre-push-budget tests passed"
