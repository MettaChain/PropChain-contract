# Property marketplace architecture

Checked against the modules in this repository. There is **no single marketplace contract**; marketplace behaviour is spread across the modules below.

| Capability | Where | Status |
|---|---|---|
| Property records, ownership, approvals | [`contracts/lib`](../contracts/lib/src/lib.rs) | Implemented |
| Sale escrow | `contracts/lib` (`create_escrow`, `release_escrow`, `refund_escrow`) | Records amounts, holds no funds; `release_escrow` appears unable to succeed (it transfers to its own caller) |
| Share listings and purchases | [`contracts/fractional`](../contracts/fractional/src/lib.rs) (`list_shares_for_sale`, `buy_shares`, `cancel_listing`) | Implemented |
| Loan marketplace (listings and offers) | [`contracts/lending`](../contracts/lending/src/lib.rs) | Implemented; it lists loans, not properties |
| Token swaps | [`contracts/dex`](../contracts/dex) | Implemented |
| NFT listings and offers | [`contract-extensions/contracts/nft_marketplace`](../contract-extensions/contracts/nft_marketplace/src/lib.rs) | Extension; keeps its own ownership map (`register_owner`), not the registry's |
| Compliance gating | [`contracts/compliance_registry`](../contracts/compliance_registry/README.md) | Optional; checked by the registry when configured |
| Cross-chain trades | [`contracts/bridge`](../contracts/bridge/src/lib.rs) (`quote_cross_chain_trade`, `register_cross_chain_trade`, `settle_cross_chain_trade`) | Intent tracking; see [cross-chain status](XCM_Cross_Chain_Asset_Transfer.md) |

## Not implemented

- A contract that lists a registry property for sale and settles payment against its transfer atomically.
- Any link between the extension NFT marketplace and the property registry.

## Related

- [Architecture](../ARCHITECTURE.md)
