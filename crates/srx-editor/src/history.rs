//! Local history snapshots, auto-save policy, read-only guard, and save-conflict detection (`FF-145`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, and `wasm32`-safe (zero wall-clock calls).

use crate::buffer::BufferError;
use crate::diff::{DiffReport, compute_line_diff};
use serde::{Deserialize, Serialize};
use srx_proto::BufferRev;
use std::collections::VecDeque;

/// Re-exported authoritative undo byte budget (`16 MiB`, owned by [`crate::undo_tree`]).
pub use crate::undo_tree::MAX_UNDO_BYTES;

/// Maximum snapshots retained inside [`LocalHistoryRing`].
pub const MAX_LOCAL_HISTORY_SNAPSHOTS: usize = 64;

/// Maximum aggregate snapshot bytes retained inside [`LocalHistoryRing`] (`4 MiB`).
pub const MAX_SNAPSHOT_BYTES: usize = 4 * 1024 * 1024;

/// Auto-save scheduling mode (`FF-145`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AutoSavePolicy {
    #[default]
    Off,
    AfterDelay {
        delay_ms: u32,
    },
    OnFocusChange,
    OnWindowChange,
}

/// Explicit read-only lock with optional operator-facing reason (`FF-145`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReadOnlyGuard {
    pub locked: bool,
    pub reason: Option<String>,
}

impl ReadOnlyGuard {
    /// Creates an unlocked guard.
    pub const fn writable() -> Self {
        Self {
            locked: false,
            reason: None,
        }
    }

    /// Creates a locked guard with an optional reason.
    pub fn locked_with_reason(reason: impl Into<String>) -> Self {
        Self {
            locked: true,
            reason: Some(reason.into()),
        }
    }

    /// Returns [`BufferError::ReadOnlyBuffer`] when locked.
    pub const fn check_writable(&self) -> Result<(), BufferError> {
        if self.locked {
            Err(BufferError::ReadOnlyBuffer)
        } else {
            Ok(())
        }
    }
}

/// Result of checking disk bytes against the expected baseline BLAKE3 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveConflictStatus {
    Clean,
    ModifiedOnDisk {
        expected_blake3: [u8; 32],
        disk_blake3: [u8; 32],
    },
}

/// Detects external disk edits by comparing BLAKE3 digests before save overwrite.
pub fn detect_save_conflict(expected_blake3: &[u8; 32], disk_bytes: &[u8]) -> SaveConflictStatus {
    let disk_blake3 = *blake3::hash(disk_bytes).as_bytes();
    if &disk_blake3 == expected_blake3 {
        SaveConflictStatus::Clean
    } else {
        SaveConflictStatus::ModifiedOnDisk {
            expected_blake3: *expected_blake3,
            disk_blake3,
        }
    }
}

/// Immutable local file history snapshot (`FF-145`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalHistorySnapshot {
    pub id: u64,
    pub rev: BufferRev,
    pub content_blake3: [u8; 32],
    pub label: String,
    pub text: String,
}

/// Bounded ring of deduplicated local history snapshots.
#[derive(Debug, Clone)]
pub struct LocalHistoryRing {
    snapshots: VecDeque<LocalHistorySnapshot>,
    next_id: u64,
    total_bytes: usize,
    max_snapshots: usize,
    max_bytes: usize,
}

impl Default for LocalHistoryRing {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalHistoryRing {
    /// Creates a ring using [`MAX_LOCAL_HISTORY_SNAPSHOTS`] and [`MAX_SNAPSHOT_BYTES`].
    pub fn new() -> Self {
        Self {
            snapshots: VecDeque::new(),
            next_id: 1,
            total_bytes: 0,
            max_snapshots: MAX_LOCAL_HISTORY_SNAPSHOTS,
            max_bytes: MAX_SNAPSHOT_BYTES,
        }
    }

    /// Creates a ring with custom limits clamped to global bounds.
    pub fn with_limits(max_snapshots: usize, max_bytes: usize) -> Self {
        Self {
            snapshots: VecDeque::new(),
            next_id: 1,
            total_bytes: 0,
            max_snapshots: max_snapshots.clamp(1, MAX_LOCAL_HISTORY_SNAPSHOTS),
            max_bytes: max_bytes.min(MAX_SNAPSHOT_BYTES),
        }
    }

    /// Records a snapshot if its BLAKE3 digest differs from the latest snapshot.
    ///
    /// Returns the snapshot ID, or `None` when deduplicated or larger than `max_bytes`.
    pub fn record_snapshot(
        &mut self,
        rev: BufferRev,
        label: impl Into<String>,
        text: impl Into<String>,
    ) -> Option<u64> {
        let text = text.into();
        if text.len() > self.max_bytes {
            return None;
        }
        let digest = *blake3::hash(text.as_bytes()).as_bytes();
        if let Some(last) = self.snapshots.back()
            && last.content_blake3 == digest
        {
            return None;
        }

        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let len = text.len();
        self.snapshots.push_back(LocalHistorySnapshot {
            id,
            rev,
            content_blake3: digest,
            label: label.into(),
            text,
        });
        self.total_bytes = self.total_bytes.saturating_add(len);

        while self.snapshots.len() > self.max_snapshots || self.total_bytes > self.max_bytes {
            if let Some(dropped) = self.snapshots.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(dropped.text.len());
            } else {
                break;
            }
        }
        Some(id)
    }

    /// Returns snapshots in chronological order (oldest first).
    pub fn list(&self) -> Vec<&LocalHistorySnapshot> {
        self.snapshots.iter().collect()
    }

    /// Looks up a snapshot by ID.
    pub fn get(&self, id: u64) -> Option<&LocalHistorySnapshot> {
        self.snapshots.iter().find(|s| s.id == id)
    }

    /// Computes a line diff from snapshot `id` to `current_text`.
    pub fn diff_against_current(&self, id: u64, current_text: &str) -> Option<DiffReport> {
        let snap = self.get(id)?;
        Some(compute_line_diff(&snap.text, current_text))
    }

    /// Returns the number of stored snapshots.
    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    /// Returns `true` when empty.
    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    /// Returns total text bytes currently retained.
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }
}
