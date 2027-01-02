#!/usr/bin/env bash
# Removes credentials that earlier runs left behind. Called first in the image and release jobs.
# Needs env: RUNNER_TEMP, GITHUB_WORKSPACE, GITHUB_RUN_ID, GITHUB_RUN_ATTEMPT.
# Only items older than 150 min are removed: no job runs longer than its 120 min timeout.
# shortcut: the 150 min age gate assumes job timeouts stay at or below 120 min, upgrade if one rises.
set -eu

fail() {
  echo "::error::clear-stale-credentials failed in run $GITHUB_RUN_ID: $1" >&2
  exit 1
}

own="creds-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
find "$RUNNER_TEMP" -mindepth 1 -maxdepth 1 -name 'creds-*' -mmin +150 ! -name "$own" \
  -exec rm -rf {} + || fail "could not remove a stale credential folder in RUNNER_TEMP"
find "$GITHUB_WORKSPACE" -maxdepth 1 -name 'gha-creds-*.json' -mmin +150 \
  -exec rm -f {} + || fail "could not remove a stale gha-creds file in GITHUB_WORKSPACE"
