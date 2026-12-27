#!/usr/bin/env bash
# Checks every `uses:` line of the workflows: the action must be pinned to a full commit SHA, and the
# `# vX` comment after it must name a tag of that action. An exact `# vX.Y.Z` must resolve to the same
# commit. A bare major `# vX` may move: its pin passes while it is an ancestor of the commit the major names.
# Needs gh with a token that can read the action repositories (GH_TOKEN in CI).
# WORKFLOWS_DIR and GH_CMD override the defaults; the tests use them with a fake gh.
set -eu

dir="${WORKFLOWS_DIR:-.github/workflows}"
gh_cmd="${GH_CMD:-gh}"
failures=0
fail() { echo "error: $*" >&2; failures=$((failures + 1)); }

# uses: owner/repo[/path]@<40-hex sha> [# vTAG]
pinned='^([^[:space:]@]+)@([0-9a-f]{40})([[:space:]]+#[[:space:]]*(v[^[:space:]]+))?[[:space:]]*$'
# docker://image@sha256:<digest>, optionally followed by a comment.
digest='@sha256:[0-9a-f]{64}([[:space:]]|$)'

for file in "$dir"/*.yml "$dir"/*.yaml; do
  [ -e "$file" ] || continue
  # Process substitution keeps the loop in this shell, so fail() counts every bad pin of the file.
  while IFS= read -r hit; do
    line_no=${hit%%:*}
    value=${hit#*uses:}
    value=${value#"${value%%[![:space:]]*}"}
    value=${value//\"/}
    value=${value//\'/}
    # Local actions come from this repository and have no pin to check.
    if [[ $value == ./* ]]; then continue; fi
    if [[ $value == docker://* ]]; then
      [[ $value =~ $digest ]] || fail "$file:$line_no: $value is not pinned to a sha256 digest"
      continue
    fi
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
      # Only a bare major (v4) may move to a newer commit. An exact release (v7.0.1) must match.
      ancestry=""
      if [[ $tag =~ ^v[0-9]+$ ]]; then
        ancestry="$("$gh_cmd" api "repos/$repo/compare/$sha...$resolved" --jq .status 2>/dev/null || true)"
      fi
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
