#!/usr/bin/env bash
# Smoke tests for scripts/test.sh. Runs a copy of it in a temporary tree with a
# stub cargo, so nothing is compiled and nothing is written to the repository.
# Usage: bash scripts/test.test.sh

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

EXT="$TMP/contract-extensions/contracts"
mkdir -p "$TMP/scripts" "$TMP/bin" "$TMP/contracts/alpha" "$TMP/tests" "$EXT/standalone" "$EXT/member"
cp "$ROOT/scripts/test.sh" "$TMP/scripts/test.sh"
touch "$TMP/contracts/alpha/Cargo.toml" "$TMP/tests/smoke.rs"
printf '[package]\nname = "standalone"\n\n[workspace]\n' > "$EXT/standalone/Cargo.toml"
printf '[package]\nname = "member"\n' > "$EXT/member/Cargo.toml"

cat > "$TMP/bin/cargo" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$CARGO_LOG"
if [[ -n "${FAIL_ON:-}" && "$*" == *"$FAIL_ON"* ]]; then exit 1; fi
EOF
printf '#!/usr/bin/env bash\n' > "$TMP/bin/cargo-contract"
chmod +x "$TMP/bin/cargo" "$TMP/bin/cargo-contract"
export CARGO_LOG="$TMP/cargo.log"

run() {
    : > "$CARGO_LOG"
    PATH="$TMP/bin:$PATH" bash "$TMP/scripts/test.sh" "$@" > "$TMP/out.log" 2>&1
}

fail() {
    echo "FAIL: $1" >&2
    cat "$TMP/out.log" >&2
    exit 1
}

run || fail "expected success when every cargo call passes"
grep -q -- "test --lib --bins" "$CARGO_LOG" || fail "workspace unit tests not run"
grep -q -- "standalone/Cargo.toml --lib" "$CARGO_LOG" || fail "extension tests not run"
if grep -q -- "member/Cargo.toml" "$CARGO_LOG"; then fail "non-standalone extension was run"; fi
grep -q "Skipping extension" "$TMP/out.log" || fail "skipped extension not reported"

for pattern in "--lib --bins" "standalone/Cargo.toml" "--test smoke" "--all-features" "contract test"; do
    if FAIL_ON="$pattern" run; then fail "a failing '$pattern' call must fail the script"; fi
done

if run --bogus; then fail "unknown option must fail"; fi
grep -q "Unknown option" "$TMP/out.log" || fail "unknown option message missing"

run --help || fail "--help must succeed"
[[ ! -s "$CARGO_LOG" ]] || fail "--help must not call cargo"

echo "test.sh smoke tests passed"
