#!/usr/bin/env bash
# Smoke tests for the scripts/load_test.sh entrypoints, using a stub cargo.
# Usage: bash scripts/load_test.test.sh

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$CARGO_LOG"
exit "${CARGO_EXIT:-0}"
EOF
chmod +x "$TMP/cargo"
export CARGO_LOG="$TMP/cargo.log"

run() {
    : > "$CARGO_LOG"
    PATH="$TMP:$PATH" bash "$ROOT/scripts/load_test.sh" "$@" > "$TMP/out.log" 2>&1
}

fail() {
    echo "FAIL: $1" >&2
    cat "$TMP/out.log" >&2
    exit 1
}

expect_pattern() {
    local command="$1" pattern="$2"
    run "$command" || fail "$command must succeed"
    grep -qx -- "test --package propchain-tests $pattern --release -- --nocapture" "$CARGO_LOG" \
        || fail "$command must run $pattern"
}

expect_pattern quick load_test_concurrent_registration_light
expect_pattern standard load_test_concurrent_registration
expect_pattern stress stress_test_
expect_pattern endurance endurance_test_
expect_pattern scalability scalability_test_memory_usage
expect_pattern mixed load_test_mixed_operations
expect_pattern rate api_rate_limit

run help || fail "help must succeed"
[[ ! -s "$CARGO_LOG" ]] || fail "help must not call cargo"
run || fail "no arguments must show help"
[[ ! -s "$CARGO_LOG" ]] || fail "no arguments must not call cargo"

if run bogus; then fail "unknown command must fail"; fi
grep -q "Unknown command" "$TMP/out.log" || fail "unknown command message missing"

if run custom; then fail "custom without a pattern must fail"; fi
[[ ! -s "$CARGO_LOG" ]] || fail "custom without a pattern must not call cargo"

if CARGO_EXIT=1 run quick; then fail "a failing cargo run must fail the script"; fi

echo "load_test.sh smoke tests passed"
