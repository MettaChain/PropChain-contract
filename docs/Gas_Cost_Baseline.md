# Gas and cost baseline

How to measure execution cost and size, and how to record a baseline. **No measured figures are recorded yet**: the tables below are to be filled from a run.

## What to measure

| Metric | Meaning | Tool |
|---|---|---|
| `gas_required` (`ref_time`, `proof_size`) | Weight a call needs | `cargo contract call` dry run |
| Storage deposit | Balance locked for new storage | same dry run |
| Wasm size | Code upload cost | [`scripts/check-wasm-size.sh`](../scripts/check-wasm-size.sh) |
| Static estimate | Ranking of expensive messages | [gas-estimator](../contract-extensions/tools/gas-estimator/README.md) |

## Reproduce

1. Record the versions: `rustc --version`, `cargo contract --version`, node version and `git rev-parse HEAD`.
2. Start a fresh local node ([`scripts/local-node.sh`](../scripts/local-node.sh), which listens on port 9945 by default).
3. Build in release mode:
   ```bash
   cargo contract build --release --manifest-path contracts/lib/Cargo.toml
   ```
4. Deploy, then dry-run each message. Without `--execute`, `cargo contract call` only estimates:
   ```bash
   cargo contract call --url ws://127.0.0.1:9945 --suri //Alice \
     --contract <ADDRESS> --message <MESSAGE> --args <ARGS>
   ```
5. Use the same storage state and arguments every time. Note them in the table, because cost depends on both.
6. For size: `./scripts/check-wasm-size.sh contracts/lib` writes `wasm-size-reports/lib.json`.
7. For the static estimate, from `contract-extensions/tools/gas-estimator`:
   ```bash
   cargo run --release -- ../../../contracts/lib/src/lib.rs
   ```

`./scripts/test.sh --gas` calls `cargo contract test --execution gas`, which current cargo-contract releases do not provide, so it is not part of this method.

## Update the baseline

Re-measure when a change touches storage layout, loops, cross-contract calls or the toolchain. Replace the row, keep the commit hash, and explain increases above 10% in the pull request.

### Call weights

| Contract | Message | State / args | ref_time | proof_size | Storage deposit | Commit |
|---|---|---|---|---|---|---|
| | | | | | | |

### Wasm size

| Contract | Bytes | Commit |
|---|---|---|
| | | |

## Related

- [DEVELOPMENT.md](../DEVELOPMENT.md)
- [Scripts reference](../scripts/README.md)
