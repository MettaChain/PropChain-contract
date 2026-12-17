# Cross-chain asset transfer: status

**XCM is not implemented.** No contract in this repository constructs or sends an XCM message.

## Implemented

[`contracts/bridge`](../contracts/bridge/src/lib.rs) is an operator-approved bridge request workflow:

- `initiate_bridge_multisig`, `sign_bridge_request` (and a signature-verified variant), `execute_bridge`
- multi-hop requests and gas estimates
- recovery and rollback: `recover_failed_bridge`, `rollback_bridge_transaction`
- travel-rule data, operator management, history and monitoring queries
- cross-chain trade intents: quote, register, attach, settle

[`bridge-message-passing`](../contract-extensions/contracts/bridge-message-passing) is a separate extension for validator-attested messages with replay protection.

## Trust model

Delivery to another chain depends on off-chain operators and relayers. A recorded execution is not proof that anything happened on the destination chain.

## Planned or missing

| Item | Status |
|---|---|
| XCM transfer of native or wrapped assets | Not implemented |
| On-chain verification of destination-chain state | Not implemented |
| Relayer implementation | Not part of the contracts |

## Related

- [Bridge tests](../contracts/bridge/src/tests.rs)
- [Architecture](../ARCHITECTURE.md)
