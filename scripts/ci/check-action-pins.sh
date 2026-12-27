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
  # Process substitution keeps the loop in this shell, so fail() counts every bad pin of the file.
  while IFS= read -r hit; do
    line_no=${hit%%:*}
    value=${hit#*uses:}
    value=${value#"${value%%[![:space:]]*}"}
    if [[ ! $value =~ $pinned ]] || [ -z "${BASH_REMATCH[4]}" ]; then
      fail "$file:$line_no: $value is not pinned to a full commit SHA with a # vTAG comment"
      continue
    fi
    spec=${BASH_REMATCH[1]}
    sha=${BASH_REMATCH[2]}
    tag=${BASH_REMATCH[4]}
    repo=$(printf '%s' "$spec" | cut -d/ -f1,2)
    if ! resolved="$("$gh_cmd" api "repos/$repo/commits/$tag" --jq .sha 2>/dev/null)"; then
      fail "$file:$line_no: cannot resolve tag $tag of $repo"
      continue
    fi
    if [ "$resolved" != "$sha" ]; then
      # A moved tag (a major such as v4) names a newer commit. The pin stays valid while it is an ancestor of that commit.
      ancestry="$("$gh_cmd" api "repos/$repo/compare/$sha...$resolved" --jq .status 2>/dev/null || true)"
      if [ "$ancestry" != ahead ]; then
        fail "$file:$line_no: $spec is pinned to $sha but $tag of $repo is $resolved"
      fi
    fi
  done < <(grep -nE '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]' "$file")
done

if [ "$failures" -gt 0 ]; then
  echo "$failures unchecked action pin(s)" >&2
  exit 1
fi
echo "all action pins match their version comments"
