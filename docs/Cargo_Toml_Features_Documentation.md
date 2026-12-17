# Cargo feature flags

Generated from the `[features]` tables of the workspace manifests.

## Common flags

| Feature | Default | Meaning |
|---------|---------|---------|
| `std` | yes | Builds against the standard library, for tests and metadata. Wasm builds turn it off |
| `ink-as-dependency` | no | Uses a contract as a library by another crate, without exporting its entry points |
| `e2e-tests` | no | Enables end-to-end tests that need a running node |

## Special flags

| Crate | Feature | Meaning |
|-------|---------|---------|
| `contracts/mock-oracle` | `mock` (**on by default**) | Deterministic prices derived from the property id. Disable for anything but testing |
| `contracts/lib` | `psp22` | Pulls in `openbrush/psp22` |
| `contracts/lib` | `__ink_dylint_*` | Internal ink! lint switches; not for direct use |
| `tests` | `security-tests` | Security test set |
| `tests` | `disabled_test` | Gates tests that are switched off |

```bash
cargo test -p propchain-tests --features security-tests
cargo build -p mock-oracle --no-default-features --features std
```

## Per crate

| Crate | Default | Other features |
|-------|---------|----------------|
| `contracts/analytics` | `std` | `ink-as-dependency` |
| `contracts/bridge` | `std` |  |
| `contracts/common` | `std` | `ink-as-dependency` |
| `contracts/compliance_registry` | `std` | `ink-as-dependency` |
| `contracts/crowdfunding` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/database` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/dex` | `std` | `ink-as-dependency` |
| `contracts/factory` | `std` | `ink-as-dependency` |
| `contracts/fees` | `std` | `ink-as-dependency` |
| `contracts/fractional` | `std` | `ink-as-dependency` |
| `contracts/gdpr` | `std` | `ink-as-dependency` |
| `contracts/governance` | `std` | `ink-as-dependency` |
| `contracts/identity` | `std` | `ink-as-dependency` |
| `contracts/insurance` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/ipfs-metadata` | `std` | `ink-as-dependency` |
| `contracts/lending` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/lib` | `std` | `ink-as-dependency`, `psp22`, `e2e-tests`, `__ink_dylint_Storage`, `__ink_dylint_EventBase`, `__ink_dylint_Constructor` |
| `contracts/metadata` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/mock-oracle` | `std`, `mock` | `mock`, `ink-as-dependency`, `e2e-tests` |
| `contracts/monitoring` | `std` | `ink-as-dependency` |
| `contracts/multicall` | `std` | `ink-as-dependency` |
| `contracts/oracle` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/prediction-market` | `std` | `ink-as-dependency` |
| `contracts/property-management` | `std` |  |
| `contracts/proxy` | `std` | `ink-as-dependency` |
| `contracts/rental-yield` | `std` | `ink-as-dependency` |
| `contracts/sanctions` | `std` | `ink-as-dependency` |
| `contracts/staking` | `std` | `ink-as-dependency` |
| `contracts/third-party` | `std` | `ink-as-dependency`, `e2e-tests` |
| `contracts/traits` | `std` |  |
| `contracts/version-registry` | `std` | `ink-as-dependency`, `e2e-tests` |
| `economic-models` | nothing |  |
| `security-audit` | none declared | |
| `tests` | `std` | `e2e-tests`, `security-tests`, `disabled_test` |

## Related

- [Development setup](../DEVELOPMENT.md)
- [Extensions catalog](../contract-extensions/README.md): extension crates declare their own features
