#!/usr/bin/env bash
# Tests check-migration-versions.sh against throwaway git repos with a bare origin.
set -eu

script="$(cd "$(dirname "$0")" && pwd)/check-migration-versions.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
failures=0

# commit <repo> [migration file...]: adds the files as empty migrations and commits.
commit() {
  repo=$1
  shift
  for file in "$@"; do mkdir -p "$(dirname "$repo/migrations/$file")"; : > "$repo/migrations/$file"; done
  git -C "$repo" add -A
  git -C "$repo" commit -q --allow-empty -m "add $*"
}

# scenario <name> "<develop files>" "<feature files>": main has V1, develop and feature branch from it.
scenario() {
  repo="$tmp/$1"
  git init -q -b main "$repo"
  git -C "$repo" config user.email test@example.com
  git -C "$repo" config user.name test
  git init -q --bare "$repo.git"
  git -C "$repo" remote add origin "$repo.git"
  mkdir "$repo/migrations"
  commit "$repo" V1__base.sql
  git -C "$repo" checkout -q -b feature
  commit "$repo" $3
  git -C "$repo" checkout -q -b develop main
  commit "$repo" $2
  git -C "$repo" push -q origin develop
  git -C "$repo" checkout -q feature
}

# check <case name> <pass|fail> <message fragment or empty>
check() {
  if out="$(cd "$repo" && bash "$script" 2>&1)"; then got=pass; else got=fail; fi
  if [ "$got" != "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -- "$3"; }; then
    echo "FAIL: $1 (want $2, got $got)"
    failures=$((failures + 1))
  else
    echo "ok: $1 ($got)"
  fi
  printf '%s\n' "$out" | sed 's/^/    /'
}

scenario duplicate "" "V2__a.sql V2__b.sql"
check "duplicate versions in tree" fail "share version 2"

scenario nested-duplicate "" "V2__a.sql workspace_delete/V2__b.sql"
check "duplicate versions in a feature folder" fail "share version 2"

scenario nested-clash "V2__dev.sql" "workspace_delete/V2__feat.sql"
check "feature-folder version already on origin/develop" fail "already has"

scenario clean "" "V2__feat.sql"
check "unique versions past develop" pass ""

scenario clash "V2__dev.sql" "V2__feat.sql"
check "version already on origin/develop" fail "already has"

scenario stale "V5__dev.sql" "V3__feat.sql"
check "version below origin/develop highest" fail "not greater than"

scenario renumbered "V2__dev.sql" "V3__feat.sql"
check "renumbered past origin/develop" pass ""

scenario offline "" "V2__feat.sql"
git -C "$repo" remote set-url origin "$tmp/missing.git"
check "origin unreachable warns and passes" pass "warning"

if [ "$failures" -gt 0 ]; then
  echo "$failures migration version test(s) failed" >&2
  exit 1
fi
echo "all migration version tests passed"
