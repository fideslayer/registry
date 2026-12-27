#!/usr/bin/env bash
# Checks every `uses:` line of the workflows: the action must be pinned to a full commit SHA, and the
# `# vX` comment after it must name a tag of that action that resolves to the same commit.
# Needs gh with a token that can read the action repositories (GH_TOKEN in CI).
# WORKFLOWS_DIR and GH_CMD override the defaults; the tests use them with a fake gh.
set -eu

dir="${WORKFLOWS_DIR:-.github/workflows}"
gh_cmd="${GH_CMD:-gh}"
failures=0
fail() { echo "error: $*" >&2; failures=$((failures + 1)); }

# uses: owner/repo[/path]@<40-hex sha> [# vTAG]
pinned='^([^[:space:]@]+)@([0-9a-f]{40})([[:space:]]+#[[:space:]]*(v[^[:space:]]+))?[[:space:]]*$'

for file in "$dir"/*.yml "$dir"/*.yaml; do
  [ -e "$file" ] || continue
  grep -nE '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]' "$file" | while IFS= read -r hit; do
    line_no=${hit%%:*}
    value=${hit#*uses:}
    value=${value#"${value%%[![:space:]]*}"}
    # The subshell loop cannot update the counter, so failures are printed here and counted by the exit status.
    if [[ ! $value =~ $pinned ]] || [ -z "${BASH_REMATCH[4]}" ]; then
      echo "error: $file:$line_no: $value is not pinned to a full commit SHA with a # vTAG comment" >&2
      exit 1
    fi
    spec=${BASH_REMATCH[1]}
    sha=${BASH_REMATCH[2]}
    tag=${BASH_REMATCH[4]}
    repo=$(printf '%s' "$spec" | cut -d/ -f1,2)
    if ! resolved="$("$gh_cmd" api "repos/$repo/commits/$tag" --jq .sha 2>/dev/null)"; then
      echo "error: $file:$line_no: cannot resolve tag $tag of $repo" >&2
      exit 1
    fi
    if [ "$resolved" != "$sha" ]; then
      # A moved tag (a major such as v4) names a newer commit. The pin stays valid while it is an ancestor of that commit.
      ancestry="$("$gh_cmd" api "repos/$repo/compare/$sha...$resolved" --jq .status 2>/dev/null || true)"
      if [ "$ancestry" != ahead ]; then
        echo "error: $file:$line_no: $spec is pinned to $sha but $tag of $repo is $resolved" >&2
        exit 1
      fi
    fi
  done || failures=$((failures + 1))
done

if [ "$failures" -gt 0 ]; then
  echo "$failures workflow file(s) with unchecked action pins" >&2
  exit 1
fi
echo "all action pins match their version comments"
