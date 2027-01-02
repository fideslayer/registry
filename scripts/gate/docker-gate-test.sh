#!/bin/sh
# Tests docker-gate.sh with a fake docker and a fake sleep first on PATH, so no Docker daemon is needed.
set -eu

script="$(cd "$(dirname "$0")" && pwd)/docker-gate.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failures=0

# stubs <case> <ready-on-check> <sleep-mode>: pg_isready succeeds from check N on (0 = never).
# sleep-mode "kill" sends TERM to the script during the readiness wait.
stubs() {
  dir="$tmp/$1"
  mkdir -p "$dir/bin"
  : > "$dir/log"
  cat > "$dir/bin/docker" <<EOF
#!/bin/sh
echo "docker \$*" >> "$dir/log"
case "\$1" in
  image) exit 0 ;;
  exec)
    n=\$(( \$(cat "$dir/checks" 2>/dev/null || echo 0) + 1 ))
    echo "\$n" > "$dir/checks"
    [ "$2" -ne 0 ] && [ "\$n" -ge "$2" ]
    ;;
  *) exit 0 ;;
esac
EOF
  chmod +x "$dir/bin/docker"
  if [ "$3" = kill ]; then
    cat > "$dir/bin/sleep" <<'EOF'
#!/bin/sh
kill -TERM "$PPID"
exit 0
EOF
  else
    printf '#!/bin/sh\nexit 0\n' > "$dir/bin/sleep"
  fi
  chmod +x "$dir/bin/sleep"
}

# run <case>: runs the script with the case's stubs on PATH; sets status.
run() {
  if PATH="$tmp/$1/bin:$PATH" sh "$script" > "$tmp/$1/out" 2>&1; then
    status=0
  else
    status=$?
  fi
}

# check <name> <command...>: counts a failure when the command fails.
check() {
  name=$1
  shift
  if ! "$@"; then
    echo "FAIL: $name"
    failures=$((failures + 1))
  fi
}

stubs never 0 plain
run never
check "never ready exits 1" test "$status" -eq 1
check "never ready reports the timeout" grep -q "did not accept TCP connections" "$tmp/never/out"
check "readiness is checked over TCP" grep -q "pg_isready -h 127.0.0.1" "$tmp/never/log"
check "never ready removes the database container" grep -q "docker rm -f .*registry-gate-[0-9]*-pg" "$tmp/never/log"
check "never ready removes the network" grep -q "docker network rm registry-gate-[0-9]*" "$tmp/never/log"
check "never ready does not start the tests" sh -c "! grep -q 'docker run --rm .*--network' '$tmp/never/log'"

stubs ready 3 plain
run ready
check "ready on check 3 exits 0" test "$status" -eq 0
check "ready starts the tests" grep -q "docker run --rm .*--network" "$tmp/ready/log"
check "success removes the database container" grep -q "docker rm -f .*registry-gate-[0-9]*-pg" "$tmp/ready/log"

stubs signal 0 kill
run signal
check "TERM exits 143" test "$status" -eq 143
check "TERM removes the database container" grep -q "docker rm -f .*registry-gate-[0-9]*-pg" "$tmp/signal/log"
check "TERM removes the network" grep -q "docker network rm registry-gate-[0-9]*" "$tmp/signal/log"

if [ "$failures" -ne 0 ]; then
  echo "$failures docker-gate check(s) failed"
  exit 1
fi
echo "docker-gate tests passed"
