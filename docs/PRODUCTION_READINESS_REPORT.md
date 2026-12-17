# Production readiness: release gates

A release is ready when every gate has recorded evidence for the exact commit being released. **No gate is marked as passed here**: this is the checklist, not a test report.

| # | Gate | Verify with | Pass when | Evidence |
|---|---|---|---|---|
| 1 | Format | `cargo fmt --all -- --check` | exit 0 | CI log |
| 2 | Lint | `cargo clippy --all-targets --all-features -- -D warnings` | exit 0 | CI log |
| 3 | Tests | `cargo test --all-features --workspace` | exit 0, no new ignored tests | CI log |
| 4 | Extension tests | `cargo test --manifest-path <crate>/Cargo.toml` for released extensions | exit 0 | log |
| 5 | Coverage | `./scripts/run_tests_with_coverage.sh` | at least 95% | report |
| 6 | Advisories and licences | `cargo audit` and `cargo deny check` | no unaccepted findings | log |
| 7 | Wasm build | `cargo contract build --release` per released contract | all build | artefacts and checksums |
| 8 | Wasm size | `./scripts/check-wasm-size.sh <dir>` | no unexplained growth | report |
| 9 | Gas | [gas baseline](Gas_Cost_Baseline.md) | recorded for changed messages | table |
| 10 | Storage compatibility | [storage-layout-diff](../contract-extensions/tools/storage-layout-diff/README.md) | no breaking change, or a tested migration | tool output |
| 11 | Deploy rehearsal | [E2E guide](Integration_E2E_Guide.md) on a contracts node | deploy and smoke calls succeed | transcript |
| 12 | Upgrade and rollback | [upgrade strategy](Contract_Upgrade_Strategy.md) | both rehearsed | transcript |
| 13 | Monitoring | [metrics export](Monitoring_Metrics_Export.md) | alerts for pause, admin change, integrity failure | dashboard link |
| 14 | Security review | external or peer review | no open critical or high findings | report |
| 15 | Keys | review | no `//Alice`, no seed in deployment records | sign-off |

## Known blockers to check

- `release_escrow` appears to reject every call (it calls `transfer_property` with the buyer as both caller and recipient, which is rejected): gate 3 or 11 must demonstrate a successful release.
- `scripts/e2e-test.sh` is a placeholder and satisfies no gate.

## Sign-off

| Release | Commit | Date | Approver |
|---|---|---|---|
| | | | |
