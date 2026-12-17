# Contract storage layout

## How ink! 5 places data

- Ordinary fields of the `#[ink(storage)]` struct are SCALE-encoded together, **in declaration order**, under the root storage key.
- Each `Mapping` value is its own cell, keyed from the field's generated storage key and the mapping key.
- Generated keys depend on the field's position in the type tree (names and types), unless a `ManualKey` is given.

## Rules for upgrade-safe changes

These matter whenever new code reads existing storage (same address).

| Change | Safe |
|---|---|
| Add a `Mapping` field | Generally yes |
| Add a plain field to the root struct | **No**: the packed value no longer decodes |
| Remove, reorder or retype a field | **No** |
| Rename a `Mapping` field | **No**: its key changes, so entries become unreachable |
| Change the fields of a stored struct | **No** without a migration |
| Append an enum variant at the end | Yes |
| Insert or reorder enum variants | **No**: discriminants change |

The root value also has a size limit (the storage buffer), so large or growing collections belong in a `Mapping`, not a `Vec` on the root.

Behind the [transparent proxy](Contract_Upgrade_Strategy.md) each implementation has separate storage, so these rules apply to migrations rather than to the address switch.

## Check before merging

Use [storage-layout-diff](../contract-extensions/tools/storage-layout-diff/README.md) on the old and new source.

## Current root layouts

Declaration order, generated from source.

### PropertyRegistry

[Source](../contracts/lib/src/lib.rs)

| # | Field | Type |
|---|---|---|
| 1 | `properties` | `Mapping<u64, PropertyInfo>` |
| 2 | `owner_properties` | `Mapping<AccountId, Vec<u64>>` |
| 3 | `property_owners` | `Mapping<u64, AccountId>` |
| 4 | `approvals` | `Mapping<u64, AccountId>` |
| 5 | `property_count` | `u64` |
| 6 | `version` | `u32` |
| 7 | `admin` | `AccountId` |
| 8 | `escrows` | `Mapping<u64, EscrowInfo>` |
| 9 | `escrow_count` | `u64` |
| 10 | `gas_tracker` | `GasTracker` |
| 11 | `compliance_registry` | `Option<AccountId>` |
| 12 | `property_badges` | `Mapping<(u64, BadgeType), Badge>` |
| 13 | `badge_verifiers` | `Mapping<AccountId, bool>` |
| 14 | `verification_requests` | `Mapping<u64, VerificationRequest>` |
| 15 | `verification_count` | `u64` |
| 16 | `appeals` | `Mapping<u64, Appeal>` |
| 17 | `appeal_count` | `u64` |
| 18 | `pause_info` | `PauseInfo` |
| 19 | `pause_guardians` | `Mapping<AccountId, bool>` |
| 20 | `oracle` | `Option<AccountId>` |
| 21 | `fee_manager` | `Option<AccountId>` |
| 22 | `fractional` | `Mapping<u64, FractionalInfo>` |
| 23 | `access_control` | `AccessControl` |
| 24 | `identity_registry` | `Option<AccountId>` |
| 25 | `min_reputation_threshold` | `u32` |
| 26 | `batch_config` | `BatchConfig` |
| 27 | `batch_operation_stats` | `BatchOperationStats` |
| 28 | `audit_trail` | `AuditTrail` |
| 29 | `cached_analytics` | `CachedAnalytics` |
| 30 | `load_metrics` | `LoadMetrics` |
| 31 | `deps` | `ContainerConfig` |
| 32 | `external_call_breakers` | `Mapping<ExternalDependency, CircuitBreakerState>` |
| 33 | `external_call_config` | `CircuitBreakerConfig` |
| 34 | `reentrancy_guard` | `ReentrancyGuard` |

### ComplianceRegistry

[Source](../contracts/compliance_registry/lib.rs)

| # | Field | Type |
|---|---|---|
| 1 | `owner` | `AccountId` |
| 2 | `verifiers` | `Mapping<AccountId, bool>` |
| 3 | `compliance_data` | `Mapping<AccountId, ComplianceData>` |
| 4 | `jurisdiction_rules` | `Mapping<Jurisdiction, JurisdictionRules>` |
| 5 | `audit_logs` | `Mapping<(AccountId, u64), AuditLog>` |
| 6 | `audit_log_count` | `Mapping<AccountId, u64>` |
| 7 | `retention_policies` | `Mapping<Jurisdiction, u32>` |
| 8 | `encrypted_data_hashes` | `Mapping<AccountId, [u8; 32]>` |
| 9 | `verification_requests` | `Mapping<u64, VerificationRequest>` |
| 10 | `request_counter` | `u64` |
| 11 | `service_providers` | `Mapping<AccountId, ServiceProvider>` |
| 12 | `account_requests` | `Mapping<AccountId, u64>` |
| 13 | `zk_compliance_contract` | `Option<AccountId>` |
| 14 | `tax_modules` | `Mapping<AccountId, bool>` |
| 15 | `tax_compliance_status` | `Mapping<AccountId, TaxComplianceStatus>` |
| 16 | `kyc_metrics` | `KycMetrics` |
| 17 | `jurisdiction_kyc_metrics` | `Mapping<Jurisdiction, KycMetrics>` |
| 18 | `sanctions_list_merkle_root` | `[u8; 32]` |
| 19 | `screening_cache` | `Mapping<AccountId, ScreeningResult>` |
| 20 | `screening_cache_ttl` | `u64` |
| 21 | `token_jurisdictions` | `Mapping<u64, TokenJurisdictionConfig>` |
| 22 | `jurisdiction_operations` | `Mapping<Jurisdiction, OperationsMatrix>` |

