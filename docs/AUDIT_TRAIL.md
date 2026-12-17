# Security audit trail

The property registry keeps an append-only, hash-chained log of security-relevant actions. Code: [`contracts/lib/src/audit.rs`](../contracts/lib/src/audit.rs); types: `SecurityEventType` and `SecuritySeverity` in [`contracts/traits`](../contracts/traits/src/lib.rs).

## Record lifecycle

1. A registry message calls `log_audit_event` (pause and resume, guardian and admin changes, escrow, badges, some rejected calls).
2. The record gets the next id (starting at 1) with actor, event type, severity, `resource_id`, `extra_data`, block number and timestamp.
3. Its `record_hash` is Blake2x256 over the previous record's hash (32 zero bytes for the first) and these fields.
4. It is indexed by actor and by event type, and `SecurityAuditEvent` is emitted.

No message updates or deletes a record.

**Failed calls:** ink! reverts state when a message returns an error, so a record written just before returning `Unauthorized` is not expected to persist on chain. Monitor failed extrinsics for rejected attempts.

## Query

| Message | Returns |
|---|---|
| `get_audit_record(id)` | The record, or `None` |
| `audit_record_count()` | Highest id |
| `audit_chain_head()` | Hash of the newest record |
| `get_audit_records_by_actor(actor, offset, limit)` | Ids; at most 50 per call |
| `get_audit_records_by_type(event_type, offset, limit)` | Ids; at most 50 per call |

## Verify

`verify_audit_integrity(from_id, to_id)` recomputes the chain over the inclusive range and emits `AuditIntegrityVerified`. It returns `false` if `from_id` is 0, the range is reversed, `to_id` exceeds the count, or a hash does not match. Cost grows with the range: keep ranges to 100 or fewer, or dry-run the call.

The chain detects records that disagree with each other. It cannot prove that an action which was never logged did not happen. For external assurance, save `audit_chain_head()` off chain at intervals and compare.

## Related

- [Monitoring and metrics export](Monitoring_Metrics_Export.md)
- The separate permission log: `get_audit_entry` in [`access_control.rs`](../contracts/traits/src/access_control.rs)
