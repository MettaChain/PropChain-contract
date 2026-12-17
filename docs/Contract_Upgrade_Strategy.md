# Contract upgrade strategy

## What the proxy does

[`contracts/proxy`](../contracts/proxy/src/lib.rs) stages a new implementation address and switches to it after a delay (`set_implementation`, wait, `confirm_implementation`; `cancel_implementation` abandons it). Admin rotation is two-step (`transfer_admin`, `accept_admin`).

It forwards calls by **cross-contract call, not delegate call**. Each implementation has its own storage, so switching the address **does not carry any state across**. The new implementation starts with whatever its constructor set.

## Consequences

| Change | Expectation |
|---|---|
| Logic only, stateless or state kept elsewhere | Deploy, stage, confirm |
| Stateful contract replaced through the proxy | Migrate the data explicitly |
| Code replaced in place at the same address (`set_code_hash`) | Storage layout must stay compatible. The core registry has no such upgrade message today |

## State versioning

- `PropertyRegistry` has a `version` field, and `ContractInitialized` reports `contract_version`. Increase it with every change to stored data.
- Give a migration an explicit "from version" and reject any other.
- Migrate in bounded batches; one message cannot walk an unbounded `Mapping` (and mappings cannot be enumerated: keep or rebuild an id index).
- Keep the old contract paused during migration so it cannot change underneath you.

## Procedure

1. Compare layouts with [storage-layout-diff](../contract-extensions/tools/storage-layout-diff/README.md). See [storage layout](Contract_Storage_Layout.md).
2. Test the upgrade and migration on a local node with realistic data.
3. Deploy the new code and record its address ([address schema](Contract_Address_Schema.md)).
4. Pause, migrate, verify counts and samples.
5. `set_implementation`, wait out the delay, `confirm_implementation`.
6. Resume. To roll back, stage the previous address again (the delay applies again).

`scripts/upgrade.sh` calls an `upgrade_to` message and hard-codes `//Alice`; the proxy has no `upgrade_to`, so do not use that script with it.

## Related

- [Proxy upgrade governance](proxy_upgrade_governance.md)
