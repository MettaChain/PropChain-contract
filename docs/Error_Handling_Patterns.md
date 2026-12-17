# Error handling patterns

## Conventions

- Each contract defines its own `Error` enum, deriving `Debug`, `PartialEq`, `Eq` and SCALE codecs, and messages return `Result<T, Error>`.
- Some enums also implement [`ContractError`](../contracts/traits/src/errors.rs), which adds `error_code`, `error_description`, `error_category` and `error_i18n_key`. Codes are grouped by range: 1-999 common, 1000s property token, 2000s escrow, 3000s bridge, 4000s oracle, 5000s fees, 6000s compliance, 7000s DEX, 8000s governance, 9000s staking.
- Append new variants at the end: the SCALE discriminant is the variant's position, so reordering breaks clients.

## What a user sees

- A returned `Err` reverts the transaction's state changes and events. The extrinsic fails with `ContractReverted`; the variant is in the return data, which a dry run shows.
- Always dry-run first and translate the variant into a message. Show `error_description` or localise by `error_i18n_key` where available.
- A panic or trap gives no variant.

## Property registry (`Error`)

[Source](../contracts/lib/src/lib.rs)

| Variant | Meaning |
|---|---|
| `PropertyNotFound` | Property does not exist in the registry |
| `Unauthorized` | Caller is not authorized for this operation |
| `InvalidMetadata` | Property metadata is invalid or malformed |
| `NotCompliant` | Recipient is not compliant with regulatory requirements |
| `ComplianceCheckFailed` | Call to the compliance registry contract failed |
| `ExternalDependencyUnavailable` | An external dependency is currently unavailable due to circuit breaker state |
| `EscrowNotFound` | Escrow does not exist |
| `EscrowAlreadyReleased` | Escrow has already been released |
| `BadgeNotFound` | Badge does not exist for this property |
| `InvalidBadgeType` | Badge type is invalid |
| `BadgeAlreadyIssued` | Badge has already been issued to this property |
| `NotVerifier` | Caller is not an authorized verifier |
| `AppealNotFound` | Appeal does not exist |
| `InvalidAppealStatus` | Appeal status does not allow this operation |
| `ComplianceRegistryNotSet` | Compliance registry contract address has not been configured |
| `OracleError` | Oracle contract returned an error |
| `ContractPaused` | Contract is currently paused |
| `AlreadyPaused` | Contract is already paused |
| `NotPaused` | Contract is not currently paused |
| `ResumeRequestAlreadyActive` | A resume request is already in progress |
| `ResumeRequestNotFound` | No active resume request exists |
| `InsufficientApprovals` | Not enough approvals to complete the operation |
| `AlreadyApproved` | Caller has already approved this operation |
| `NotAuthorizedToPause` | Caller is not authorized to pause the contract |
| `IdentityVerificationFailed` | Identity verification failed |
| `InsufficientReputation` | Insufficient reputation for operation |
| `IdentityNotFound` | Identity not found |
| `IdentityRegistryNotSet` | Identity registry not configured |
| `ZeroAddress` | Provided address is the zero address (all zeros) |
| `StringTooLong` | Input string exceeds maximum allowed length |
| `StringEmpty` | Input string is empty when a value is required |
| `ValueOutOfBounds` | Numeric value is out of acceptable bounds |
| `BatchSizeExceeded` | Input batch exceeds the configured max_batch_size |
| `SelfTransferNotAllowed` | Cannot transfer or approve to yourself |
| `InvalidRange` | Range is invalid (min > max) |
| `ReentrantCall` | Reentrancy guard detected a reentrant call |

## Compliance registry (`Error`)

[Source](../contracts/compliance_registry/lib.rs)

| Variant | Meaning |
|---|---|
| `NotAuthorized` | Caller is not authorized |
| `NotVerified` | User is not verified |
| `VerificationExpired` | Verification has expired |
| `HighRisk` | User has high risk level |
| `ProhibitedJurisdiction` | Jurisdiction is prohibited |
| `AlreadyVerified` | User already verified |
| `ConsentNotGiven` | Consent not given |
| `DataRetentionExpired` | Data retention period expired |
| `InvalidRiskScore` | Invalid risk score |
| `InvalidDocumentType` | Invalid document type |
| `JurisdictionNotSupported` | Jurisdiction not supported |
| `SanctionsCheckFailed` | Sanctions check failed |
| `OperationNotAllowed` | Operation not allowed for this token's jurisdiction |
| `TokenNotFound` | Token not found in jurisdiction registry |
| `InvalidOperation` | Invalid operation specified |

## Transparent proxy (`ProxyError`)

[Source](../contracts/proxy/src/lib.rs)

| Variant | Meaning |
|---|---|
| `Unauthorized` | Caller is not the admin. |
| `NoPendingUpgrade` | No upgrade has been staged. |
| `DelayNotElapsed` | The delay period has not yet elapsed. |
| `InvalidImplementation` | The provided address is the zero address. |
| `ImplementationCallFailed` | The implementation call reverted. |
| `InvalidUpgradeDelay` | The requested upgrade delay is outside `[MIN_UPGRADE_DELAY_BLOCKS, MAX_UPGRADE_DELAY_BLOCKS]`.  Appended last so no existing discriminant moves. |
| `InvalidAdmin` | The provided address is the zero address where a live account (admin or pending admin) is required.  Appended after `InvalidUpgradeDelay` so no existing discriminant moves. |
| `NoPendingAdminTransfer` | `accept_admin` was called but no admin transfer is pending. |

## Known limitation: `release_escrow`

`release_escrow` requires the caller to be the buyer, then calls `transfer_property(property_id, buyer)` as that caller. `transfer_property` rejects a transfer to the caller, so from the code a release appears to always fail with `SelfTransferNotAllowed`. This has not been confirmed by a test run.

## Related

- [Extension error handling](../contract-extensions/docs/INK_ERROR_HANDLING.md)
