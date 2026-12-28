#!/usr/bin/env bash
# Refuses duplicate migration versions, and versions that clash with or trail origin/develop.
set -eu

failures=0
# fail <check id> <message>: prints the id, so a failed run names its rule.
fail() { echo "error[$1]: $2" >&2; failures=$((failures + 1)); }
version_of() { basename "$1" | sed -n 's/^V\([0-9][0-9]*\)__.*/\1/p'; }

# a. Duplicate versions among the migration files in this tree. Feature folders under migrations/
#    hold migrations too, so the search is recursive.
declare -A seen=()
while IFS= read -r file; do
  version="$(version_of "$file")"
  [ -n "$version" ] || continue
  number=$((10#$version))
  if [ -n "${seen[$number]:-}" ]; then
    fail a "$file and ${seen[$number]} share version $number"
  else
    seen[$number]="$file"
  fi
done < <(find migrations -type f -name 'V[0-9]*__*.sql' | sort)

# b. Added migrations against origin/develop.
if ! git fetch --quiet origin develop; then
  echo "warning: could not fetch origin develop; skipping the check against develop" >&2
else
  declare -A on_develop=()
  highest=0
  while IFS= read -r file; do
    version="$(version_of "$file")"
    [ -n "$version" ] || continue
    number=$((10#$version))
    on_develop[$number]=1
    if [ "$number" -gt "$highest" ]; then highest=$number; fi
  done < <(git ls-tree -r --name-only origin/develop migrations/)

  while IFS= read -r file; do
    version="$(version_of "$file")"
    [ -n "$version" ] || continue
    number=$((10#$version))
    if [ -n "${on_develop[$number]:-}" ]; then
      fail b "$file reuses version $number, which origin/develop already has"
    elif [ "$number" -le "$highest" ]; then
      fail c "$file has version $number, not greater than origin/develop's highest V$highest"
    fi
  done < <(git diff --name-only --diff-filter=A origin/develop...HEAD -- migrations/)
fi

if [ "$failures" -gt 0 ]; then
  echo "Rebase this branch on origin/develop and renumber the migration(s) above." >&2
  exit 1
fi
