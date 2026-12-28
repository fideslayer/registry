#!/usr/bin/env bash
# Starts gcp-staging.yml on the infrastructure develop branch. Called by staging-image.yml.
# Needs env: GH_TOKEN, INFRA, GITHUB_SERVER_URL, GITHUB_REPOSITORY, GITHUB_RUN_ID, GITHUB_STEP_SUMMARY, GITHUB_OUTPUT.
set -eu

if [ -z "$GH_TOKEN" ]; then
  echo "::notice::INFRA_DISPATCH_TOKEN is not set. Skipping the staging apply."
  exit 0
fi

run_url="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID"

# One error path: the sentence is written once and sent to the annotation and the job summary.
fail() {
  local gh_error text
  gh_error=$(printf '%s' "$1" | tr '\n' ' ')
  text="Staging apply was not started in run $run_url. Run gcp-staging.yml by hand. gh said: $gh_error"
  echo "::error::$text"
  echo "$text" >> "$GITHUB_STEP_SUMMARY"
  # The issue step reads this output, so the alert carries the gh error.
  echo "error=$gh_error" >> "$GITHUB_OUTPUT"
  exit 1
}

if ! out=$(gh workflow run gcp-staging.yml --repo "$INFRA" --ref develop 2>&1); then
  fail "$out"
fi
echo "Started gcp-staging.yml on $INFRA develop. It applies that branch, which may not be the commit of this run." >> "$GITHUB_STEP_SUMMARY"
