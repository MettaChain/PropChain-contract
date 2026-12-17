# Integration and end-to-end guide

Local node, deploy, invoke. Written from the sources and cargo-contract 4.x usage; the flow has not been executed for this document.

## 1. Prerequisites

The toolchain from [DEVELOPMENT.md](../DEVELOPMENT.md), `cargo-contract` 4.x, and a node **with `pallet-contracts`**, such as [`substrate-contracts-node`](https://github.com/paritytech/substrate-contracts-node).

`scripts/local-node.sh` and `docker-compose.yml` use `substrate-node-template`, which does not include `pallet-contracts` by default, so uploads against it are expected to fail.

## 2. Start the node

```bash
substrate-contracts-node --dev
```

Expected: blocks are reported and RPC listens on `ws://127.0.0.1:9944`.

## 3. Build

```bash
cargo contract build --release --manifest-path contracts/lib/Cargo.toml
```

Expected: a `.contract` bundle, `.wasm` and metadata under `target/ink/`.

## 4. Deploy

```bash
cargo contract upload --manifest-path contracts/lib/Cargo.toml --suri //Alice -x
cargo contract instantiate --manifest-path contracts/lib/Cargo.toml --constructor new --suri //Alice -x
```

Expected: a code hash, then a contract address. Keep the address.

## 5. Invoke

Register a property:

```bash
cargo contract call --manifest-path contracts/lib/Cargo.toml --contract <ADDRESS> \
  --message register_property \
  --args '{ location: "12 Main St", size: 250, legal_description: "Lot 7", valuation: 500000, documents_url: "ipfs://example" }' \
  --suri //Alice -x
```

Expected: success with a `PropertyRegistered` event carrying `property_id` 1.

Read it back (dry run, no `-x`):

```bash
cargo contract call --manifest-path contracts/lib/Cargo.toml --contract <ADDRESS> \
  --message get_property --args 1 --suri //Alice
```

Expected: `Some` with Alice as owner. `property_count` returns 1.

Failure check: `get_property` with id 99 returns `None`.

Escrow: `create_escrow` works for the owner, but see the limitation in [error handling](Error_Handling_Patterns.md#known-limitation-release_escrow) before relying on `release_escrow`.

## Automated tests

| Command | What it covers |
|---|---|
| `cargo test -p propchain-tests` | Off-chain integration tests; no node needed |

[`tests/integration_tests.rs`](../tests/integration_tests.rs) holds `ink_e2e` tests, but it is neither a target in `tests/Cargo.toml` nor included by `tests/lib.rs`, so Cargo does not run it.

`scripts/e2e-test.sh` is a placeholder that exits successfully without testing anything.

## Related

- [Address records](Contract_Address_Schema.md)
- [Scripts](../scripts)
