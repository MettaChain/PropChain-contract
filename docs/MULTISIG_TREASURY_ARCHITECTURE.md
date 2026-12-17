# Multisig and treasury architecture

The implementation is two separate extension contracts. They are not wired to each other.

## `multi-sig-wallet`

[Source](../contract-extensions/contracts/multi-sig-wallet/src/lib.rs)

- Exactly three distinct owners, fixed at construction; 2 approvals required.
- `propose(to, amount)`, `approve(id)`, `execute(id)`, all owner-only.
- A proposal ledger only: **`execute` marks the proposal executed and moves no value.**

## `dao_treasury`

[Source](../contract-extensions/contracts/dao_treasury/src/lib.rs)

- Holds funds (`deposit`, payable constructor).
- `propose_spending` is open to anyone; `approve_proposal` and `reject_proposal` need the `governance` account or the admin; `execute_proposal` transfers an approved amount and is open to anyone.
- `set_auto_approve_threshold` (admin) makes proposals at or below the threshold approved on creation.

**Risk:** with a non-zero threshold, anyone can propose a small payment to themselves and execute it, repeatedly, until the treasury is drained. Keep it at 0 unless that is intended.

## Using them together

Passing the multisig's address as `governance` does not work as is: the wallet never calls other contracts. An m-of-n treasury needs the wallet to execute cross-contract calls, or the treasury to require several approvals itself. Neither exists.

## Test

```bash
cargo test --manifest-path contract-extensions/contracts/multi-sig-wallet/Cargo.toml
```

`dao_treasury` has no `[workspace]` table, so it cannot be tested on its own yet ([catalog](../contract-extensions/README.md)).
