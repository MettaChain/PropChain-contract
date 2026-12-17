# Load testing script

[`scripts/load_test.sh`](../scripts/load_test.sh) (PowerShell: [`load_test.ps1`](../scripts/load_test.ps1)) runs `cargo test -p propchain-tests` with a name filter. It measures off-chain test execution, not a live node.

## Commands

| Command | Filter | Matching tests in `tests/` today |
|---|---|---|
| `quick` | `load_test_concurrent_registration_light` | **none** |
| `standard` | `load_test_concurrent_registration` | **none** |
| `stress` | `stress_test_` | **none** (see below) |
| `endurance` | `endurance_test_` | **none** |
| `scalability` | `scalability_test_memory_usage` | **none** |
| `mixed` | `load_test_mixed_operations` | **none** |
| `rate` | `api_rate_limit` | **none** |
| `full` | empty filter | the whole test package (asks first) |
| `custom <pattern>` | your pattern | whatever matches |

**A filter that matches nothing still exits successfully.** Check the `running N tests` line before treating a run as evidence.

`--debug` drops `--release`; `--quiet` and `--verbose` change output.

## Load tests that are not built

`stress_test_many_registrations` and `stress_test_many_transfers` ([`performance_benchmarks.rs`](../tests/performance_benchmarks.rs)) and the `load_test_*` staking tests ([`staking_load_tests.rs`](../tests/staking_load_tests.rs)) exist as files, but neither file is a target in `tests/Cargo.toml` nor a module of `tests/lib.rs`. Cargo therefore does not compile them, and **none of the named commands currently runs a load test**. Adding the two files to `tests/lib.rs` or as `[[test]]` targets is the needed follow-up.

The thresholds printed by `help` (success rate, latency, throughput) are targets in the help text; they apply only where a test asserts them.

## Script self-test

```bash
bash scripts/load_test.test.sh
```

Uses a stub cargo to check the entrypoints without compiling.
