# Scripts reference

Run scripts from the repository root. Read a script before running it against anything other than a local node. This reference was written from the script sources; the scripts were not executed.

## Setup and local environment

| Script | What it does | Prerequisites | Inputs | Safe use |
|---|---|---|---|---|
| [`setup.sh`](setup.sh) | Installs Rust, cargo-contract and project tooling | `curl`, network | none | Installs software; pipes the rustup installer into `sh` |
| [`setup-pre-commit.sh`](setup-pre-commit.sh) | Installs git pre-commit hooks | Git, Cargo | `--test-only` | Writes to your local hook setup |
| [`local-node.sh`](local-node.sh) | Starts or stops a dev node | `substrate-node-template` | `start`, `stop`, `restart`; `NODE_WS_PORT`, `RPC_PORT` | Listens on all interfaces with `--rpc-cors all`; private machines only |
| [`start-test-env.sh`](start-test-env.sh) | Starts `docker-compose.test.yml` and waits for health | Docker, `curl` | none | Waits forever if the node never becomes healthy |
| [`dev-watch.sh`](dev-watch.sh) | Rebuilds and retests on file changes | `cargo-watch` | `WATCH_PATHS`, `CONTRACT`, `BUILD_FLAGS`, `TEST_FLAGS` | Local only |

## Build, test and checks

| Script | What it does | Prerequisites | Inputs | Safe use |
|---|---|---|---|---|
| [`build.sh`](build.sh) | Lints, tests and builds contracts | Cargo, cargo-contract | `--release`, `--clean`, `--format`, `--no-lint`, `--no-test`, `--docs`, `--no-verify` | `--format` rewrites source; `--clean` removes build output |
| [`test.sh`](test.sh) | Unit and integration tests | Cargo | `--no-unit`, `--no-integration`, `--e2e`, `--coverage`, `--benchmarks`, `--gas` | `--benchmarks` may install `cargo-criterion` |
| [`test.test.sh`](test.test.sh) | Smoke test of `test.sh` with a stub cargo | Bash | none | Compiles nothing |
| [`e2e-test.sh`](e2e-test.sh) | **Placeholder**: parses options and exits successfully | Bash | `--network`, `--scenario` | Does not test anything; do not treat a pass as E2E evidence |
| [`load_test.sh`](load_test.sh) | Load, stress and endurance tests | Cargo | `quick`, `standard`, `stress`, `endurance`, `scalability`, `mixed`, `rate`, `full`, `custom <pattern>`; `--debug` | Only `stress`, `full` and matching `custom` patterns find tests in `tests/`; the other filters match no test name, so a pass proves nothing. `full` asks for confirmation |
| [`load_test.ps1`](load_test.ps1) | PowerShell version of the load runner | PowerShell, Cargo | same commands | Local only |
| [`load_test.test.sh`](load_test.test.sh) | Smoke test of `load_test.sh` with a stub cargo | Bash | none | Compiles nothing |
| [`run_tests_with_coverage.sh`](run_tests_with_coverage.sh) | Coverage report in `coverage/`, 95% threshold | `cargo-tarpaulin` | none | Installs tarpaulin if missing |
| [`generate_test_report.sh`](generate_test_report.sh) | Runs tests and writes `reports/` | Cargo | none | Overwrites earlier reports |
| [`health-check.sh`](health-check.sh) | Checks toolchain, build and tests | Rust, Cargo | `--skip-tests`, `--skip-build` | Read-only apart from build output |
| [`check_clippy_config.sh`](check_clippy_config.sh) | Fails if `clippy.toml` has unknown keys | nightly Clippy | optional config path; `CLIPPY_TOOLCHAIN` | Builds a throwaway crate |
| [`validate_api_docs.sh`](validate_api_docs.sh) | Checks rustdoc completeness and examples | Bash, Cargo | none | Read-only checks |
| [`verify_doc_sync.sh`](verify_doc_sync.sh) | Compares signatures in `docs/` with `contracts/` | Bash | none | Read-only checks |
| [`check-wasm-size.sh`](check-wasm-size.sh) | Builds one contract and records its Wasm size | cargo-contract | `<contract-dir>` | Writes `wasm-size-reports/` |
| [`build-release-artifacts.sh`](build-release-artifacts.sh) | Builds and checksums release files | cargo-contract, `sha256sum` | `<contract-dir>` | Writes `release-artifacts/` |

## Deployment and interaction

These can send transactions. Use `//Alice` only on a local node, pass real keys through the environment, and never commit them.

| Script | What it does | Prerequisites | Inputs | Safe use |
|---|---|---|---|---|
| [`deploy.sh`](deploy.sh) | Builds, uploads and instantiates contracts; records addresses | cargo-contract, `jq`, Bash 4+ | `--network`, `--contract`, `--verify`, `--list`, `--rollback [DIR]`, `--skip-tests`; `SURI`, `NETWORK` | Writes `deployments/<network>/`; the record includes `deployedBy`, which is the SURI itself |
| [`deploy_access_control.sh`](deploy_access_control.sh) | Deploys and configures AccessControl | cargo-contract, `jq` | `--network`; `SURI`, `HOST_CONTRACT`, `CACHE_TTL_BLOCKS` | Also records the SURI in `deployedBy` |
| [`deploy_property_registry.sh`](deploy_property_registry.sh) | Deploys PropertyRegistry | cargo-contract | `SURI` (required), `NODE_URL`, `CONSTRUCTOR`, `CONSTRUCTOR_ARGS` | Check `NODE_URL` first |
| [`deploy_pausable.sh`](deploy_pausable.sh) | Deploys the Pausable contract | cargo-contract | same as above | Check `NODE_URL` first |
| [`deploy_tokenization.sh`](deploy_tokenization.sh) | Deploys the Tokenization contract | cargo-contract | same as above | Check `NODE_URL` first |
| [`deploy_reentrancy_guard.sh`](deploy_reentrancy_guard.sh) | Deploys the registry that embeds the guard | cargo-contract | `SURI`, `URL` | Check `URL` first |
| [`deploy_proxy.sh`](deploy_proxy.sh) | Deploys the transparent proxy | cargo-contract | `<implementation> <admin> [node_url] [suri]` | Check the admin address; it controls upgrades |
| [`upgrade.sh`](upgrade.sh) | Uploads new code and calls `upgrade_to` | cargo-contract | `<proxy_address> <wasm_path>` | Hard-codes `//Alice`: local nodes only |
| [`playground.sh`](playground.sh) | Interactive menu for common calls | cargo-contract, `jq` | `NETWORK`, `SURI`, `--help` | Calls are real transactions |
| [`demo-mock-oracle.sh`](demo-mock-oracle.sh) | Demo of the mock oracle | cargo-contract, running node | `NODE`, `SURI` | Local nodes only |

## Operations and maintenance

| Script | What it does | Prerequisites | Inputs | Safe use |
|---|---|---|---|---|
| [`backup.sh`](backup.sh) | Archives contracts, deployments and config | `tar`, `sha256sum` | `[backup_dir]` | Keeps the last 30 archives and removes older ones; archives may hold the SURI from deployment records |
| [`archive-events.sh`](archive-events.sh) | Moves old `contract_events` rows to `events_archive` | `psql` | `DATABASE_URL`, number of days | Modifies the database; back it up first |
| [`log-analyzer.sh`](log-analyzer.sh) | Filters NDJSON event logs | `jq` | `--input`, `--event`, `--contract`, `--account`, `--category`, `--after`, `--before` | Read-only |
| [`import_github_issues.sh`](import_github_issues.sh) | Creates a fixed set of GitHub issues | `gh`, signed in | none | Not idempotent: each run creates the issues again |

[`test_accounts.rs`](test_accounts.rs) is not a script: it holds the public development account addresses.

See also: [DEVELOPMENT.md](../DEVELOPMENT.md), [extension scripts](../contract-extensions/scripts).
