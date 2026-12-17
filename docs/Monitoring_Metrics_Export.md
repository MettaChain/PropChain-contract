# Monitoring and metrics export

How contract events map to off-chain metrics. The repository emits the events; it does not ship a finished exporter, so the metric names below are a recommended convention.

## Property registry ([`contracts/lib`](../contracts/lib/src/lib.rs))

| Event | Suggested metric | Type | Labels |
|---|---|---|---|
| `PropertyRegistered`, `BatchPropertiesRegistered` | `propchain_properties_registered_total` | counter (add `count` for batches) | |
| `PropertyTransferred`, `BatchPropertyTransferred`, `BatchPropertyTransferredToMultiple` | `propchain_transfers_total` | counter | |
| `EscrowCreated` / `EscrowReleased` / `EscrowRefunded` | `propchain_escrows_total` | counter | `outcome` |
| `BatchOperationCompleted` | `propchain_batch_failed_items_total` | counter (`failed_items`) | `operation_code` |
| `BadgeIssued` / `BadgeRevoked` | `propchain_badges_total` | counter | `action`, `badge_type` |
| `ContractPaused` / `ContractResumed` | `propchain_paused` | gauge 1/0 | |
| `AdminChanged` | `propchain_admin_changes_total` | counter; alert on any | |
| `SecurityAuditEvent` | `propchain_security_events_total` | counter | `event_type`, `severity` |
| `AuditIntegrityVerified` | `propchain_audit_integrity_failures_total` | counter when `is_valid` is false | |

## Monitoring contract ([`contracts/monitoring`](../contracts/monitoring/src/lib.rs))

| Event | Suggested metric |
|---|---|
| `OperationRecorded` | `propchain_operations_total{operation, success}` |
| `AlertTriggered` | `propchain_alerts_total{alert_type}`, with `current_value` against `threshold` |
| `HealthStatusChanged` | `propchain_health_status` gauge |
| `SnapshotTaken` | `propchain_snapshots_total` |

It also answers queries: `health_check`, `get_system_status`, `get_performance_metrics(operation)` and `get_metrics_snapshot(slot)`.

## Export

1. Subscribe to `Contracts.ContractEmitted` on the node and decode with the contract's metadata.
2. Deduplicate on block hash and event index, and count finalized blocks only.
3. For ad-hoc analysis, write one JSON object per line with an `event` name and `timestamp`, then:
   ```bash
   ./scripts/log-analyzer.sh --input events.ndjson --format summary
   ```

Do not use the `transaction_hash` field for correlation: the registry emits zeros.

## Related

- [Audit trail](AUDIT_TRAIL.md)
- [`scripts/log-analyzer.sh`](../scripts/log-analyzer.sh), [`contract-extensions/scripts/setup-event-indexer.sh`](../contract-extensions/scripts/setup-event-indexer.sh)
