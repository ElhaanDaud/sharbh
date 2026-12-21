//! Crash-safe idempotent outbox relay mirroring `srx-kernel.db` into `srx-audit.db` (`K-INV-06`).

use crate::{AuditStore, KernelStore};
use srx_kernel::{AuditLedger, KernelError, OutboxRelay};

/// Maximum number of `audit_outbox` entries drained in one batch.
pub const MAX_OUTBOX_DRAIN_BATCH: usize = 4_096;

/// Single-threaded relay draining unmirrored `audit_outbox` entries into `srx-audit.db`.
pub struct SqliteOutboxRelay<'a> {
    kernel: &'a KernelStore,
    audit: &'a AuditStore,
}

impl<'a> SqliteOutboxRelay<'a> {
    /// Creates an outbox relay bound to one kernel store and one audit store.
    pub const fn new(kernel: &'a KernelStore, audit: &'a AuditStore) -> Self {
        Self { kernel, audit }
    }
}

impl OutboxRelay for SqliteOutboxRelay<'_> {
    fn drain_batch(&self, limit: usize, now_ns: i64) -> Result<u64, KernelError> {
        if limit == 0 {
            return Ok(0);
        }
        let bounded = limit.min(MAX_OUTBOX_DRAIN_BATCH);
        let entries = self.kernel.unmirrored_outbox_entries(bounded)?;
        let mut drained = 0u64;
        for entry in entries {
            self.audit.append_idempotent(&entry)?;
            self.kernel.mark_outbox_mirrored(entry.outbox_seq, now_ns)?;
            drained += 1;
        }
        Ok(drained)
    }

    fn pending_count(&self) -> Result<u64, KernelError> {
        self.kernel.unmirrored_outbox_count()
    }
}
