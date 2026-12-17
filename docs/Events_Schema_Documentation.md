# Events schema

Field tables for the registry, escrow and compliance flows, generated from the `#[ink(event)]` definitions. "Indexed" fields are topics and can be filtered on.

Notes: registry events that have `transaction_hash` set it to zeros; use the block hash and event index instead. `event_version` identifies the payload shape.

## Property registry

Source: [`contracts/lib/src/lib.rs`](../contracts/lib/src/lib.rs)

### `PropertyRegistered`

| Field | Type | Indexed |
|---|---|---|
| `property_id` | `u64` | yes |
| `owner` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `location` | `String` |  |
| `size` | `u64` |  |
| `valuation` | `u128` |  |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |

### `PropertyTransferred`

| Field | Type | Indexed |
|---|---|---|
| `property_id` | `u64` | yes |
| `from` | `AccountId` | yes |
| `to` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |
| `transferred_by` | `AccountId` |  |

### `PropertyMetadataUpdated`

| Field | Type | Indexed |
|---|---|---|
| `property_id` | `u64` | yes |
| `owner` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `old_location` | `String` |  |
| `new_location` | `String` |  |
| `old_valuation` | `u128` |  |
| `new_valuation` | `u128` |  |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |

### `ApprovalGranted`

| Field | Type | Indexed |
|---|---|---|
| `property_id` | `u64` | yes |
| `owner` | `AccountId` | yes |
| `approved` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |

### `ApprovalCleared`

| Field | Type | Indexed |
|---|---|---|
| `property_id` | `u64` | yes |
| `owner` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |

### `AdminChanged`

| Field | Type | Indexed |
|---|---|---|
| `old_admin` | `AccountId` | yes |
| `new_admin` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |
| `changed_by` | `AccountId` |  |

## Escrow

Emitted by the same contract.

### `EscrowCreated`

| Field | Type | Indexed |
|---|---|---|
| `escrow_id` | `u64` | yes |
| `property_id` | `u64` | yes |
| `buyer` | `AccountId` | yes |
| `seller` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `amount` | `u128` |  |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |

### `EscrowReleased`

| Field | Type | Indexed |
|---|---|---|
| `escrow_id` | `u64` | yes |
| `property_id` | `u64` | yes |
| `buyer` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `amount` | `u128` |  |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |
| `released_by` | `AccountId` |  |

### `EscrowRefunded`

| Field | Type | Indexed |
|---|---|---|
| `escrow_id` | `u64` | yes |
| `property_id` | `u64` | yes |
| `seller` | `AccountId` | yes |
| `event_version` | `u8` | yes |
| `amount` | `u128` |  |
| `timestamp` | `u64` |  |
| `block_number` | `u32` |  |
| `transaction_hash` | `Hash` |  |
| `refunded_by` | `AccountId` |  |

## Compliance registry

Source: [`contracts/compliance_registry/lib.rs`](../contracts/compliance_registry/lib.rs)

### `VerificationUpdated`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `status` | `VerificationStatus` |  |
| `timestamp` | `Timestamp` |  |

### `ComplianceCheckPerformed`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `passed` | `bool` |  |
| `timestamp` | `Timestamp` |  |

### `ConsentUpdated`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `consent_status` | `ConsentStatus` |  |
| `timestamp` | `Timestamp` |  |

### `DataRetentionExpired`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `timestamp` | `Timestamp` |  |

### `AuditLogCreated`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `action` | `u8` |  |
| `timestamp` | `Timestamp` |  |

### `VerificationRequestCreated`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `request_id` | `u64` | yes |
| `jurisdiction` | `Jurisdiction` |  |
| `timestamp` | `Timestamp` |  |

### `ServiceProviderRegistered`

| Field | Type | Indexed |
|---|---|---|
| `provider` | `AccountId` | yes |
| `service_type` | `u8` |  |
| `timestamp` | `Timestamp` |  |

### `TaxComplianceStatusUpdated`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `jurisdiction_code` | `u32` |  |
| `outstanding_tax` | `Balance` |  |
| `timestamp` | `Timestamp` |  |

### `AddressFlagged`

| Field | Type | Indexed |
|---|---|---|
| `account` | `AccountId` | yes |
| `status` | `ScreeningStatus` |  |
| `matched_lists` | `Vec<SanctionsList>` |  |
| `timestamp` | `u64` |  |

### `SanctionsListUpdated`

| Field | Type | Indexed |
|---|---|---|
| `merkle_root` | `[u8; 32]` |  |
| `updated_by` | `AccountId` |  |
| `timestamp` | `u64` |  |

### `TokenJurisdictionUpdated`

| Field | Type | Indexed |
|---|---|---|
| `token_id` | `u64` | yes |
| `jurisdiction` | `Jurisdiction` |  |
| `is_active` | `bool` |  |
| `timestamp` | `Timestamp` |  |

### `JurisdictionOperationsUpdated`

| Field | Type | Indexed |
|---|---|---|
| `jurisdiction` | `Jurisdiction` | yes |
| `timestamp` | `Timestamp` |  |

## Other registry events

Not tabulated here: `ContractInitialized`, `BatchPropertiesRegistered`, `BatchPropertyTransferred`, `BatchMetadataUpdated`, `BatchPropertyTransferredToMultiple`, `BatchOperationCompleted`, `BadgeIssued`, `BadgeRevoked`, `VerificationRequested`, `VerificationReviewed`, `AppealSubmitted`, `AppealResolved`, `VerifierUpdated`, `ContractPaused`, `ResumeRequested`, `ResumeApproved`, `ContractResumed`, `PauseGuardianUpdated`, `SecurityAuditEvent`, `AuditIntegrityVerified`, `ServiceRegistered`.

## Related

- [Event design patterns](../contract-extensions/docs/event-design-patterns.md)
