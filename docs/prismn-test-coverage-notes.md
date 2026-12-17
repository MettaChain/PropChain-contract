# Test coverage notes (#1587 - #1590)

The crate paths named in these issues do not exist on `main`. Tests were added to the closest real modules instead.

| Issue | Path named | What exists instead |
|-------|-----------|---------------------|
| #1587 | `contracts/vault-factory/src/lib.rs` | `contract-extensions/contracts/yield_vault` (vault logic; no vault factory exists) |
| #1588 | `contracts/zk-verifier/src/lib.rs` | `contract-extensions/contracts/decentralized_identity` (document-hash registry; no zk verifier exists) |
| #1589 | `contracts/inheritance/src/lib.rs` | No inheritance, estate or succession contract exists; nothing tested |
| #1590 | `contracts/price-oracle/src/lib.rs` | `contract-extensions/contracts/multi-source-oracle` |
