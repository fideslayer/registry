#!/usr/bin/env bash
# Tests check-action-pins.sh against workflow files, with a fake gh that answers the tag lookups.
set -eu

script="$(cd "$(dirname "$0")" && pwd)/check-action-pins.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
failures=0

sha_a=$(printf '%040d' 1)
sha_b=$(printf '%040d' 2)

# The fake gh answers `api repos/<owner>/<repo>/commits/<tag> --jq .sha` from $tmp/tags: "<path> <sha>" per line.
cat > "$tmp/gh" <<'EOF'
#!/usr/bin/env bash
path=$2
line="$(grep -F -- "$path " "$TAGS_FILE" || true)"
[ -n "$line" ] || exit 1
printf '%s\n' "${line##* }"
EOF
chmod +x "$tmp/gh"
export GH_CMD="$tmp/gh" TAGS_FILE="$tmp/tags"

# scenario <name> <tags file lines...>: sets up an empty workflows folder and the fake lookups.
reset() {
  rm -rf "$tmp/workflows"
  mkdir "$tmp/workflows"
  printf '%s\n' "$@" > "$tmp/tags"
}

# check <case name> <pass|fail> <message fragment or empty>
check() {
  if out="$(WORKFLOWS_DIR="$tmp/workflows" bash "$script" 2>&1)"; then got=pass; else got=fail; fi
  if [ "$got" != "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -- "$3"; }; then
    echo "FAIL: $1 (want $2, got $got)"
    failures=$((failures + 1))
  else
    echo "ok: $1 ($got)"
  fi
  printf '%s\n' "$out" | sed 's/^/    /'
}

reset "repos/actions/checkout/commits/v7.0.1 $sha_a" "repos/actions/checkout/commits/v7 $sha_a"
cat > "$tmp/workflows/ok.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a # v7.0.1
      - uses: actions/checkout@$sha_a # v7
EOF
check "pins match their version comments" pass "all action pins match"

reset "repos/actions/checkout/commits/v7.0.1 $sha_b"
cat > "$tmp/workflows/mismatch.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a # v7.0.1
EOF
check "pin differs from the tag" fail "is pinned to $sha_a but v7.0.1"

# The major tag moved forward: the pin is an ancestor of the new commit, so it passes.
reset "repos/actions/checkout/commits/v7 $sha_b" "repos/actions/checkout/compare/$sha_a...$sha_b ahead"
cat > "$tmp/workflows/moved.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a # v7
EOF
check "moved major tag, pin is an ancestor of it" pass "all action pins match"

# The exact release moved forward too, but an exact release must match its commit, so it fails.
reset "repos/actions/checkout/commits/v7.0.1 $sha_b" "repos/actions/checkout/compare/$sha_a...$sha_b ahead"
cat > "$tmp/workflows/moved.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a # v7.0.1
EOF
check "exact release, pin is an ancestor of the moved tag" fail "is pinned to $sha_a but v7.0.1"

# The major tag moved to another history: the pin is not an ancestor, so it fails.
reset "repos/actions/checkout/commits/v7 $sha_b" "repos/actions/checkout/compare/$sha_a...$sha_b diverged"
cat > "$tmp/workflows/moved.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a # v7
EOF
check "moved major tag, pin is not an ancestor of it" fail "is pinned to $sha_a but v7 of"

reset "repos/actions/checkout/commits/v7.0.1 $sha_a"
cat > "$tmp/workflows/nocomment.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a
EOF
check "pin without a version comment" fail "not pinned to a full commit SHA"

rm -f "$tmp/workflows/nocomment.yml"
cat > "$tmp/workflows/tagref.yml" <<'EOF'
jobs:
  j:
    steps:
      - uses: actions/checkout@v7
EOF
check "action pinned to a tag, not a SHA" fail "not pinned to a full commit SHA"

rm -f "$tmp/workflows/tagref.yml"
cat > "$tmp/workflows/unknown.yml" <<EOF
jobs:
  j:
    steps:
      - uses: example/missing@$sha_a # v1.0.0
EOF
check "tag that does not exist" fail "cannot resolve tag v1.0.0 of example/missing"

reset "repos/actions/checkout/commits/v7.0.1 $sha_a"
rm -f "$tmp/workflows/unknown.yml"
cat > "$tmp/workflows/comment.yml" <<EOF
jobs:
  j:
    steps:
      # uses: example/none@v1 is only a comment and is not checked
      - uses: actions/checkout@$sha_a # v7.0.1
EOF
check "commented-out uses line is ignored" pass "all action pins match"

reset "repos/actions/checkout/commits/v7.0.1 $sha_a"
cat > "$tmp/workflows/forms.yml" <<EOF
jobs:
  j:
    steps:
      - uses: "actions/checkout@$sha_a # v7.0.1"
      - uses: ./.github/actions/local
      - uses: docker://ghcr.io/example/tool@sha256:$(printf '%064d' 3)
EOF
check "quoted pin, local action and docker digest pass" pass "all action pins match"

reset "repos/actions/checkout/commits/v7.0.1 $sha_a"
cat > "$tmp/workflows/dockertag.yml" <<EOF
jobs:
  j:
    steps:
      - uses: docker://alpine:3.20
EOF
check "docker image pinned to a tag" fail "is not pinned to a sha256 digest"

# Two bad pins in one file: the check must report both, not stop at the first.
reset "repos/actions/checkout/commits/v7.0.1 $sha_b"
cat > "$tmp/workflows/two.yml" <<EOF
jobs:
  j:
    steps:
      - uses: actions/checkout@$sha_a
      - uses: actions/checkout@$sha_a # v7.0.1
EOF
errors="$(WORKFLOWS_DIR="$tmp/workflows" bash "$script" 2>&1 || true)"
if [ "$(printf '%s\n' "$errors" | grep -c '^error:')" -eq 2 ]; then
  echo "ok: every bad pin in a file is reported"
else
  echo "FAIL: every bad pin in a file is reported"
  printf '%s\n' "$errors" | sed 's/^/    /'
  failures=$((failures + 1))
fi

if [ "$failures" -gt 0 ]; then
  echo "$failures check(s) failed" >&2
  exit 1
fi
echo "all check-action-pins tests passed"
