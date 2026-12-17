# Contract Extensions

This folder contains self-contained extensions to the PropChain smart contract suite.

## Purpose

The main codebase (`contracts/`, `tests/`, `scripts/`, etc.) is undergoing active cleanup and refactoring by the core team. To keep new work isolated, all external additions live here.

## Subfolders

| Subfolder | Contents |
|-----------|---------|
| `contracts/` | New ink! contract modules |
| `tests/` | Unit, integration, and fuzz tests |
| `tools/` | Deployment, analysis, and CLI tools |
| `docs/` | Contract documentation and architecture notes |
| `examples/` | Usage examples and integration demos |
| `scripts/` | Build, test, and automation scripts |

## Catalog

Commands run from the repository root. None of these crates is a member of the root workspace.

**Status** is read from the source and manifest, not from a test run:

- **Implemented**: has its own `[workspace]`, so it builds on its own.
- **Minimal**: the same, but a small ledger-style implementation (many move no value).
- **Needs `[workspace]`**: the manifest has no `[workspace]` table, so Cargo refuses to build it from its own manifest.

The test count is the number of `#[test]` / `#[ink::test]` attributes when this catalog was written.

### Contracts (56)

| Name | Purpose | Status | Tests | Test command |
|------|---------|--------|-------|--------------|
| [bridge-message-passing](contracts/bridge-message-passing/README.md) | Cross-chain arbitrary message passing with validator attestations, replay protection and retry/cancel | Implemented | 24 | `cargo test --manifest-path contract-extensions/contracts/bridge-message-passing/Cargo.toml` |
| [compliance-transaction-monitor](contracts/compliance-transaction-monitor/README.md) | Real-time transaction monitoring rules (velocity, round-trip, structuring, high-value) for compliance | Implemented | 23 | `cargo test --manifest-path contract-extensions/contracts/compliance-transaction-monitor/Cargo.toml` |
| [concentrated-liquidity-dex](contracts/concentrated-liquidity-dex/README.md) | Tick-range (concentrated) liquidity positions with active-range swaps and per-position fee accounting | Implemented | 22 | `cargo test --manifest-path contract-extensions/contracts/concentrated-liquidity-dex/Cargo.toml` |
| [credit_score_oracle](contracts/credit_score_oracle) | Credit score oracle contract | Needs `[workspace]` | 7 | not runnable yet |
| [cross_chain_bridge](contracts/cross_chain_bridge) | Cross chain bridge contract | Needs `[workspace]` | 6 | not runnable yet |
| [dao_treasury](contracts/dao_treasury) | Dao treasury contract | Needs `[workspace]` | 8 | not runnable yet |
| [decentralized_identity](contracts/decentralized_identity) | Minimal identity registry: each account manages the hash of its own identity document | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/decentralized_identity/Cargo.toml` |
| [dex_multihop_router](contracts/dex_multihop_router) | Dex multihop router contract | Needs `[workspace]` | 11 | not runnable yet |
| [document-registry](contracts/document-registry) | Minimal document registry keyed by content hash; the registrant can revoke | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/document-registry/Cargo.toml` |
| [dynamic_reward_rate](contracts/dynamic_reward_rate) | Dynamic reward rate contract | Needs `[workspace]` | 7 | not runnable yet |
| [english_auction](contracts/english_auction) | Additional bid/settlement edge-case tests for the English auction (#1597) | Needs `[workspace]` | 9 | not runnable yet |
| [flash_liquidation_auction](contracts/flash_liquidation_auction) | Flash liquidation auction contract | Needs `[workspace]` | 5 | not runnable yet |
| [flash_loan](contracts/flash_loan) | Flash loan contract | Needs `[workspace]` | 7 | not runnable yet |
| [governance_timelock](contracts/governance_timelock) | Governance timelock contract | Needs `[workspace]` | 8 | not runnable yet |
| [hoa_voting](contracts/hoa_voting) | Hoa voting contract | Needs `[workspace]` | 5 | not runnable yet |
| [insurance-pool](contracts/insurance-pool) | Minimal insurance pool ledger: members record contributions, the admin approves claims. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/insurance-pool/Cargo.toml` |
| [limit_order_book_dex](contracts/limit_order_book_dex) | Minimal limit order book: makers post orders, takers fill them fully or partly. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/limit_order_book_dex/Cargo.toml` |
| [liquid_staking_derivative](contracts/liquid_staking_derivative) | Liquid staking derivative contract | Needs `[workspace]` | 10 | not runnable yet |
| [liquidity_mining](contracts/liquidity_mining) | Minimal liquidity mining ledger: the admin records providers' liquidity and reward grants. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/liquidity_mining/Cargo.toml` |
| [lmsr-prediction-market](contracts/lmsr-prediction-market/README.md) | LMSR automated market maker for prediction markets with no_std exp/ln approximations | Implemented | 27 | `cargo test --manifest-path contract-extensions/contracts/lmsr-prediction-market/Cargo.toml` |
| [margin_trading](contracts/margin_trading) | Minimal margin ledger: traders record collateral and open one leveraged position of up to 5x. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/margin_trading/Cargo.toml` |
| [merkle_rewards_distributor](contracts/merkle_rewards_distributor) | Additional claim/proof tests for the Merkle rewards distributor (#1596) | Needs `[workspace]` | 8 | not runnable yet |
| [milestone-crowdfunding](contracts/milestone-crowdfunding/README.md) | Crowdfunding with escrowed funds released per milestone after backer approval | Implemented | 27 | `cargo test --manifest-path contract-extensions/contracts/milestone-crowdfunding/Cargo.toml` |
| [multi-sig-wallet](contracts/multi-sig-wallet) | Minimal three-owner, two-approval proposal ledger. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/multi-sig-wallet/Cargo.toml` |
| [multi-source-oracle](contracts/multi-source-oracle/README.md) | Multi-source price aggregation with median, outlier removal, stale detection and confidence | Implemented | 16 | `cargo test --manifest-path contract-extensions/contracts/multi-source-oracle/Cargo.toml` |
| [nft_marketplace](contracts/nft_marketplace) | Nft marketplace contract | Implemented | 6 | `cargo test --manifest-path contract-extensions/contracts/nft_marketplace/Cargo.toml` |
| [parametric_insurance](contracts/parametric_insurance) | Parametric insurance contract | Needs `[workspace]` | 1 | not runnable yet |
| [property_crowdfunding](contracts/property_crowdfunding) | Minimal all-or-nothing campaign ledger with a goal and a deadline. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/property_crowdfunding/Cargo.toml` |
| [property_escrow](contracts/property_escrow) | Property escrow contract | Needs `[workspace]` | 3 | not runnable yet |
| [property_launchpad](contracts/property_launchpad) | Minimal launchpad ledger: the owner opens a raise, anyone records commitments up to the cap. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/property_launchpad/Cargo.toml` |
| [property_lease](contracts/property_lease) | Property lease contract | Implemented | 5 | `cargo test --manifest-path contract-extensions/contracts/property_lease/Cargo.toml` |
| [property_maintenance](contracts/property_maintenance) | Property maintenance contract | Needs `[workspace]` | 1 | not runnable yet |
| [property_options](contracts/property_options) | Property options contract | Implemented | 7 | `cargo test --manifest-path contract-extensions/contracts/property_options/Cargo.toml` |
| [property_title_registry](contracts/property_title_registry) | Property title registry contract | Needs `[workspace]` | 2 | not runnable yet |
| [property_yield_distributor](contracts/property_yield_distributor) | Minimal pro-rata yield ledger: the admin assigns shares and records yield, holders claim. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/property_yield_distributor/Cargo.toml` |
| [real_estate_valuation_oracle](contracts/real_estate_valuation_oracle) | Minimal valuation oracle: the admin approves appraisers, who publish the latest property valuation | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/real_estate_valuation_oracle/Cargo.toml` |
| [rebalancing-pools](contracts/rebalancing-pools/README.md) | Auto-rebalancing share pool that keeps target allocation weights across property types | Implemented | 16 | `cargo test --manifest-path contract-extensions/contracts/rebalancing-pools/Cargo.toml` |
| [rent_distribution](contracts/rent_distribution) | Minimal rent split ledger between two co-owners, in basis points. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/rent_distribution/Cargo.toml` |
| [rent_to_own](contracts/rent_to_own) | Minimal rent-to-own ledger: recorded tenant payments accumulate towards a price. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/rent_to_own/Cargo.toml` |
| [rental_agreement](contracts/rental_agreement) | Minimal rental agreement: a landlord proposes, the named tenant accepts, either party ends it | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/rental_agreement/Cargo.toml` |
| [reputation_system](contracts/reputation_system) | Minimal reputation system: each account may rate another once, from 1 to 5 | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/reputation_system/Cargo.toml` |
| [revenue_splitter](contracts/revenue_splitter) | Revenue splitter contract | Needs `[workspace]` | 2 | not runnable yet |
| [sealed_bid_auction](contracts/sealed_bid_auction) | Minimal commit-reveal auction. Records the winner only; no value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/sealed_bid_auction/Cargo.toml` |
| [stableswap_amm](contracts/stableswap_amm) | Stableswap amm contract | Implemented | 6 | `cargo test --manifest-path contract-extensions/contracts/stableswap_amm/Cargo.toml` |
| [staking_rewards](contracts/staking_rewards) | Minimal staking ledger: each staked unit earns one reward unit per 100 blocks. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/staking_rewards/Cargo.toml` |
| [subscription_billing](contracts/subscription_billing) | Minimal subscription ledger: subscribers record one payment per period. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/subscription_billing/Cargo.toml` |
| [tenant-onboarding](contracts/tenant-onboarding/README.md) | Tenant onboarding pipeline: application, approval, lease signing and move-in | Implemented | 11 | `cargo test --manifest-path contract-extensions/contracts/tenant-onboarding/Cargo.toml` |
| [time_locked_vault](contracts/time_locked_vault) | Minimal time-locked vault ledger: a deposit can be released to its owner only after the unlock block. No value is moved | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/time_locked_vault/Cargo.toml` |
| [token_vesting](contracts/token_vesting) | Token vesting contract | Implemented | 7 | `cargo test --manifest-path contract-extensions/contracts/token_vesting/Cargo.toml` |
| [upgradeable-factory](contracts/upgradeable-factory/README.md) | Factory that deploys proxies and manages implementation upgrades with layout checks | Implemented | 12 | `cargo test --manifest-path contract-extensions/contracts/upgradeable-factory/Cargo.toml` |
| [upgradeable-proxy](contracts/upgradeable-proxy/README.md) | Delegate-call proxy whose implementation can be switched by its factory | Implemented | 5 | `cargo test --manifest-path contract-extensions/contracts/upgradeable-proxy/Cargo.toml` |
| [verifiable-credentials](contracts/verifiable-credentials/README.md) | W3C-style verifiable credentials: issue, verify, revoke and expire on-chain | Implemented | 14 | `cargo test --manifest-path contract-extensions/contracts/verifiable-credentials/Cargo.toml` |
| [volume-fee-tiers](contracts/volume-fee-tiers/README.md) | Volume-based fee tiers with a rolling 24-hour window | Implemented | 15 | `cargo test --manifest-path contract-extensions/contracts/volume-fee-tiers/Cargo.toml` |
| [vote_delegation](contracts/vote_delegation) | Vote delegation contract | Needs `[workspace]` | 3 | not runnable yet |
| [whale_transfer_guard](contracts/whale_transfer_guard) | Minimal transfer-limit checker that a token contract could consult | Minimal | 3 | `cargo test --manifest-path contract-extensions/contracts/whale_transfer_guard/Cargo.toml` |
| [yield_vault](contracts/yield_vault) | Yield vault contract | Needs `[workspace]` | 3 | not runnable yet |

### Test crates (24)

| Name | Purpose | Status | Tests | Test command |
|------|---------|--------|-------|--------------|
| [bridge-validator-consensus-tests](tests/bridge-validator-consensus-tests) | Unit tests for bridge validator consensus and signature thresholds (#1451) | Implemented | 16 | `cargo test --manifest-path contract-extensions/tests/bridge-validator-consensus-tests/Cargo.toml` |
| [crowdfunding-state-machine-tests](tests/crowdfunding-state-machine-tests) | Unit tests for the crowdfunding campaign state machine (#1453) | Implemented | 16 | `cargo test --manifest-path contract-extensions/tests/crowdfunding-state-machine-tests/Cargo.toml` |
| [dex-swap-invariant-tests](tests/dex-swap-invariant-tests) | Unit tests for DEX pool swap math and invariants (#1449) | Implemented | 17 | `cargo test --manifest-path contract-extensions/tests/dex-swap-invariant-tests/Cargo.toml` |
| [fees-distribution-tests](tests/fees-distribution-tests) | Unit tests for fee calculation and distribution (#1460) | Implemented | 17 | `cargo test --manifest-path contract-extensions/tests/fees-distribution-tests/Cargo.toml` |
| [fractional-token-math-tests](tests/fractional-token-math-tests) | Unit tests for fractional ownership share and pool math (#1456): balances, | Implemented | 21 | `cargo test --manifest-path contract-extensions/tests/fractional-token-math-tests/Cargo.toml` |
| [gdpr-consent-tests](tests/gdpr-consent-tests) | Unit tests for the GDPR consent contract (#1459) | Implemented | 17 | `cargo test --manifest-path contract-extensions/tests/gdpr-consent-tests/Cargo.toml` |
| [governance-proposal-lifecycle-tests](tests/governance-proposal-lifecycle-tests) | Unit tests for the governance proposal lifecycle (#1447): | Implemented | 18 | `cargo test --manifest-path contract-extensions/tests/governance-proposal-lifecycle-tests/Cargo.toml` |
| [identity-recovery-tests](tests/identity-recovery-tests) | Unit tests for the identity contract's creation, verification and social | Implemented | 18 | `cargo test --manifest-path contract-extensions/tests/identity-recovery-tests/Cargo.toml` |
| [insurance-claims-tests](tests/insurance-claims-tests) | Unit tests for insurance policy claims and payouts (#1452) | Implemented | 12 | `cargo test --manifest-path contract-extensions/tests/insurance-claims-tests/Cargo.toml` |
| [ipfs-metadata-storage-tests](tests/ipfs-metadata-storage-tests) | Unit tests for the IPFS metadata registry: CID storage and retrieval, access | Implemented | 19 | `cargo test --manifest-path contract-extensions/tests/ipfs-metadata-storage-tests/Cargo.toml` |
| [lending-liquidation-tests](tests/lending-liquidation-tests) | Unit tests for lending liquidation logic (#1448) | Implemented | 14 | `cargo test --manifest-path contract-extensions/tests/lending-liquidation-tests/Cargo.toml` |
| [lending-oracle-liquidation-tests](tests/lending-oracle-liquidation-tests) | Integration tests for lending liquidation driven by an oracle price feed | Implemented | 11 | `cargo test --manifest-path contract-extensions/tests/lending-oracle-liquidation-tests/Cargo.toml` |
| [monitoring-alert-propagation-tests](tests/monitoring-alert-propagation-tests) | Integration tests for monitoring alert propagation (#1532) | Implemented | 13 | `cargo test --manifest-path contract-extensions/tests/monitoring-alert-propagation-tests/Cargo.toml` |
| [monitoring-alert-tests](tests/monitoring-alert-tests) | Unit tests for the monitoring contract's alert thresholds, trigger evaluation | Implemented | 16 | `cargo test --manifest-path contract-extensions/tests/monitoring-alert-tests/Cargo.toml` |
| [multicall-batching-tests](tests/multicall-batching-tests) | Unit tests for multicall batch validation and administration (#1461) | Implemented | 12 | `cargo test --manifest-path contract-extensions/tests/multicall-batching-tests/Cargo.toml` |
| [oracle-price-feed-tests](tests/oracle-price-feed-tests) | Unit tests for the oracle contract's price-feed updates (#1450) | Implemented | 14 | `cargo test --manifest-path contract-extensions/tests/oracle-price-feed-tests/Cargo.toml` |
| [prediction-market-resolution-tests](tests/prediction-market-resolution-tests) | Unit tests for prediction market resolution (#1457): proposal, dispute | Implemented | 15 | `cargo test --manifest-path contract-extensions/tests/prediction-market-resolution-tests/Cargo.toml` |
| [property-management-lease-tests](tests/property-management-lease-tests) | Unit tests for property management registration and lease transfer of | Implemented | 15 | `cargo test --manifest-path contract-extensions/tests/property-management-lease-tests/Cargo.toml` |
| [proxy-upgrade-tests](tests/proxy-upgrade-tests) | Unit tests for the transparent proxy contract (#1462) | Implemented | 15 | `cargo test --manifest-path contract-extensions/tests/proxy-upgrade-tests/Cargo.toml` |
| [sanctions-screening-tests](tests/sanctions-screening-tests) | Unit tests for the sanctions screening contract (#1458) | Implemented | 15 | `cargo test --manifest-path contract-extensions/tests/sanctions-screening-tests/Cargo.toml` |
| [staking-governance-voting-tests](tests/staking-governance-voting-tests) | Integration tests for the staking-to-governance voting-power flow (#1521) | Implemented | 11 | `cargo test --manifest-path contract-extensions/tests/staking-governance-voting-tests/Cargo.toml` |
| [staking-reward-edge-case-tests](tests/staking-reward-edge-case-tests) | Unit tests for staking reward calculation edge cases (#1446) | Implemented | 22 | `cargo test --manifest-path contract-extensions/tests/staking-reward-edge-case-tests/Cargo.toml` |
| [third-party-integration-tests](tests/third-party-integration-tests/README.md) | Adapter around the compiled third-party service registry | Implemented | 13 | `cargo test --manifest-path contract-extensions/tests/third-party-integration-tests/Cargo.toml` |
| [version-registry-tests](tests/version-registry-tests) | Unit tests for the version registry (#1463) | Implemented | 15 | `cargo test --manifest-path contract-extensions/tests/version-registry-tests/Cargo.toml` |

### Tools (13)

| Name | Purpose | Status | Tests | Test command |
|------|---------|--------|-------|--------------|
| [access-control-audit](tools/access-control-audit/README.md) | Audits ink! contract messages for access control coverage | Implemented | 12 | `cargo test --manifest-path contract-extensions/tools/access-control-audit/Cargo.toml` |
| [bridge-security-model](tools/bridge-security-model/README.md) | Economic model of cross-chain bridge security: validator incentives, collusion cost, attack profitability and stress tests | Implemented | 21 | `cargo test --manifest-path contract-extensions/tools/bridge-security-model/Cargo.toml` |
| [call-graph-analyzer](tools/call-graph-analyzer/README.md) | Builds the call graph of an ink! contract: internal and cross-contract calls, cycles and call depth | Implemented | 15 | `cargo test --manifest-path contract-extensions/tools/call-graph-analyzer/Cargo.toml` |
| [dependency-audit](tools/dependency-audit/README.md) | Audits Cargo.toml dependencies under a folder for vulnerabilities, licenses and version pinning | Implemented | 17 | `cargo test --manifest-path contract-extensions/tools/dependency-audit/Cargo.toml` |
| [economic-simulators](tools/economic-simulators/README.md) | Deterministic, seeded economic simulators for PropChain extensions | Implemented | 12 | `cargo test --manifest-path contract-extensions/tools/economic-simulators/Cargo.toml` |
| [event-completeness-checker](tools/event-completeness-checker/README.md) | Checks that every state-changing ink! message emits an event | Implemented | 10 | `cargo test --manifest-path contract-extensions/tools/event-completeness-checker/Cargo.toml` |
| [fuzz-harness-gen](tools/fuzz-harness-gen/README.md) | Generates proptest fuzzing harnesses for the #[ink(message)]s of an ink! contract | Implemented | 12 | `cargo test --manifest-path contract-extensions/tools/fuzz-harness-gen/Cargo.toml` |
| [gas-estimator](tools/gas-estimator/README.md) | Estimates gas for each #[ink(message)] by static analysis of its body | Implemented | 19 | `cargo test --manifest-path contract-extensions/tools/gas-estimator/Cargo.toml` |
| [overflow-detector](tools/overflow-detector/README.md) | Detects unchecked integer arithmetic and truncating casts in ink! contract sources | Implemented | 17 | `cargo test --manifest-path contract-extensions/tools/overflow-detector/Cargo.toml` |
| [protocol-revenue-model](tools/protocol-revenue-model/README.md) | Projects protocol fee revenue, fee distribution and treasury growth under volume scenarios | Implemented | 21 | `cargo test --manifest-path contract-extensions/tools/protocol-revenue-model/Cargo.toml` |
| [reentrancy-scanner](tools/reentrancy-scanner/README.md) | Scans ink! contract sources for reentrancy vulnerabilities | Implemented | 14 | `cargo test --manifest-path contract-extensions/tools/reentrancy-scanner/Cargo.toml` |
| [storage-layout-diff](tools/storage-layout-diff/README.md) | Compares the #[ink(storage)] layout of two contract versions for upgrade safety | Implemented | 16 | `cargo test --manifest-path contract-extensions/tools/storage-layout-diff/Cargo.toml` |
| [wasm-size-analyzer](tools/wasm-size-analyzer/README.md) | Analyzes ink! contract WASM size and suggests optimizations | Implemented | 18 | `cargo test --manifest-path contract-extensions/tools/wasm-size-analyzer/Cargo.toml` |

See also the [command matrix](../README.md#build-and-test-command-matrix), [`scripts/ci-test.sh`](scripts/ci-test.sh) and the guides in [`docs/`](docs).

## Rules

1. **Stay in this folder.** All new files must be under `contract-extensions/`.
2. **Do not modify the main codebase** (`contracts/`, `tests/`, `scripts/`, etc.) unless an issue explicitly requires it.
3. **Follow existing conventions.** Match the coding style and module structure in the main codebase.
4. **Write tests.** Every contract module should include comprehensive tests.
5. **Use ink! framework patterns.** Follow existing contract patterns (storage, events, errors, modifiers).
6. **Run clippy.** Ensure `cargo clippy` passes with no warnings.
7. **Run tests.** Ensure `cargo test` passes before submitting a PR.
