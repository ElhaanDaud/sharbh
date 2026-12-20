section: Fixed
* Hardened `AuditStore::append_idempotent` and `KernelStore::enqueue_audit_outbox` with `BEGIN IMMEDIATE` transactions, `SQLITE_OPEN_NOFOLLOW`, and conflict checks (`t-cli-report-flow`).
* Added `INV-GUI-09` metadata validation in `ReportEngine::build_audit_entry`, `write_atomic_batch_under` symlink/prefix pre-checks, deterministic UUIDv8 event IDs, Unix private state-dir and DB permission checks, and segment-boundary path redaction.
