//! Bounded undo/redo transaction stack, local history snapshots, auto-save policy,
//! read-only guard, and save-conflict detection (`FF-145`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, and `wasm32`-safe (zero wall-clock calls).

use crate::buffer::{BufferError, MultiCursorState, RopeBuffer, TextBuffer, TextEdit};
use crate::diff::{DiffReport, compute_line_diff};
use serde::{Deserialize, Serialize};
use srx_proto::{BufferRev, ByteOffset};
use std::collections::VecDeque;

/// Maximum undo transactions retained inside [`UndoRedoStack`].
pub const MAX_UNDO_GROUPS: usize = 1_024;

/// Maximum aggregate deleted/inserted byte footprint retained across undo and redo stacks (`16 MiB`).
pub const MAX_UNDO_BYTES: usize = 16 * 1024 * 1024;

/// Maximum snapshots retained inside [`LocalHistoryRing`].
pub const MAX_LOCAL_HISTORY_SNAPSHOTS: usize = 64;

/// Maximum aggregate snapshot bytes retained inside [`LocalHistoryRing`] (`4 MiB`).
pub const MAX_SNAPSHOT_BYTES: usize = 4 * 1024 * 1024;

/// Single reversible byte-addressed edit inside an [`UndoTransaction`].
///
/// Forward application replaces `range_start..range_start + deleted_text.len()` with `inserted_text`.
/// Inverse application replaces `range_start..range_start + inserted_text.len()` with `deleted_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoEditRecord {
    pub range_start: ByteOffset,
    pub deleted_text: String,
    pub inserted_text: String,
}

impl UndoEditRecord {
    fn byte_footprint(&self) -> usize {
        self.deleted_text
            .len()
            .saturating_add(self.inserted_text.len())
    }
}

/// Atomic group of reversible edits with cursor snapshots and revision links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoTransaction {
    pub id: u64,
    pub label: Option<String>,
    pub edits: Vec<UndoEditRecord>,
    pub cursors_before: MultiCursorState,
    pub cursors_after: MultiCursorState,
    pub revision_before: BufferRev,
    pub revision_after: BufferRev,
    pub byte_footprint: usize,
}

/// Bounded transaction-based undo/redo stack decoupled from [`RopeBuffer`].
#[derive(Debug, Clone)]
pub struct UndoRedoStack {
    undo: VecDeque<UndoTransaction>,
    redo: VecDeque<UndoTransaction>,
    saved_rev: BufferRev,
    next_id: u64,
    undo_bytes: usize,
    redo_bytes: usize,
    max_groups: usize,
    max_bytes: usize,
}

impl Default for UndoRedoStack {
    fn default() -> Self {
        Self::new(BufferRev(0))
    }
}

impl UndoRedoStack {
    /// Creates an empty undo/redo stack marked clean at `saved_rev`.
    pub fn new(saved_rev: BufferRev) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            saved_rev,
            next_id: 1,
            undo_bytes: 0,
            redo_bytes: 0,
            max_groups: MAX_UNDO_GROUPS,
            max_bytes: MAX_UNDO_BYTES,
        }
    }

    /// Creates a stack with custom group and byte bounds clamped to global caps.
    pub fn with_limits(saved_rev: BufferRev, max_groups: usize, max_bytes: usize) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            saved_rev,
            next_id: 1,
            undo_bytes: 0,
            redo_bytes: 0,
            max_groups: max_groups.clamp(1, MAX_UNDO_GROUPS),
            max_bytes: max_bytes.min(MAX_UNDO_BYTES),
        }
    }

    /// Applies `edits` atomically to `buffer` and records an inverse transaction.
    ///
    /// Empty `edits` returns the current revision without clearing redo history.
    pub fn apply_and_record(
        &mut self,
        buffer: &mut RopeBuffer,
        edits: &[TextEdit],
        cursors_before: MultiCursorState,
        cursors_after: MultiCursorState,
        label: Option<String>,
    ) -> Result<BufferRev, BufferError> {
        if edits.is_empty() {
            return Ok(buffer.rev());
        }
        if buffer.is_read_only() {
            return Err(BufferError::ReadOnlyBuffer);
        }

        // Validate bounds, char boundaries, and non-overlap before mutating buffer.
        let mut sorted: Vec<&TextEdit> = edits.iter().collect();
        sorted.sort_by_key(|e| (e.range.start.0, e.range.end.0));
        for pair in sorted.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if (a.range.start == b.range.start
                && a.range.end == b.range.end
                && a.range.start == a.range.end)
                || b.range.start < a.range.end
            {
                return Err(BufferError::OverlappingEdits);
            }
        }

        // Capture deleted pre-images in ascending order of original buffer offsets.
        let mut captured: Vec<(ByteOffset, String, &str)> = Vec::with_capacity(sorted.len());
        for edit in &sorted {
            let deleted = buffer.slice_utf8(edit.range.clone())?;
            captured.push((edit.range.start, deleted, edit.replacement.as_str()));
        }

        let revision_before = buffer.rev();
        let revision_after = buffer.apply_batch(revision_before, edits)?;

        // Convert captured edits into sequential coordinates matching post-edit buffer layout.
        // Applying records in ascending order with cumulative delta matches exact inverse offsets.
        let mut records: Vec<UndoEditRecord> = Vec::with_capacity(captured.len());
        let mut byte_footprint = 0usize;
        let mut delta: i128 = 0;
        for (orig_start, deleted_text, inserted_str) in captured {
            let shifted_i128 = (orig_start.0 as i128).saturating_add(delta);
            let shifted_start = ByteOffset(u64::try_from(shifted_i128.max(0)).unwrap_or(u64::MAX));
            let del_len = deleted_text.len() as i128;
            let ins_len = inserted_str.len() as i128;
            let rec = UndoEditRecord {
                range_start: shifted_start,
                deleted_text,
                inserted_text: inserted_str.to_owned(),
            };
            byte_footprint = byte_footprint.saturating_add(rec.byte_footprint());
            records.push(rec);
            delta = delta.saturating_add(ins_len).saturating_sub(del_len);
        }

        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);

        let tx = UndoTransaction {
            id,
            label,
            edits: records,
            cursors_before,
            cursors_after,
            revision_before,
            revision_after,
            byte_footprint,
        };

        self.redo.clear();
        self.redo_bytes = 0;

        self.undo_bytes = self.undo_bytes.saturating_add(tx.byte_footprint);
        self.undo.push_back(tx);
        self.evict_undo_over_limit();

        Ok(revision_after)
    }

    /// Reverts the most recent undo transaction and restores its pre-edit cursors.
    ///
    /// Returns `Ok(None)` when the undo stack is empty.
    pub fn undo(
        &mut self,
        buffer: &mut RopeBuffer,
    ) -> Result<Option<MultiCursorState>, BufferError> {
        if buffer.is_read_only() {
            return Err(BufferError::ReadOnlyBuffer);
        }
        let Some(tx) = self.undo.back() else {
            return Ok(None);
        };

        // Apply inverse edits sequentially in reverse order so post-edit coordinates stay exact.
        let mut expected = buffer.rev();
        for rec in tx.edits.iter().rev() {
            let end = ByteOffset(
                rec.range_start
                    .0
                    .saturating_add(rec.inserted_text.len() as u64),
            );
            let inverse = TextEdit {
                range: rec.range_start..end,
                replacement: rec.deleted_text.clone(),
            };
            expected = buffer.apply_batch(expected, &[inverse])?;
        }

        let Some(tx) = self.undo.pop_back() else {
            return Ok(None);
        };
        self.undo_bytes = self.undo_bytes.saturating_sub(tx.byte_footprint);
        let cursors = tx.cursors_before.clone();
        self.redo_bytes = self.redo_bytes.saturating_add(tx.byte_footprint);
        self.redo.push_back(tx);
        Ok(Some(cursors))
    }

    /// Re-applies the most recent undone transaction and restores its post-edit cursors.
    ///
    /// Returns `Ok(None)` when the redo stack is empty.
    pub fn redo(
        &mut self,
        buffer: &mut RopeBuffer,
    ) -> Result<Option<MultiCursorState>, BufferError> {
        if buffer.is_read_only() {
            return Err(BufferError::ReadOnlyBuffer);
        }
        let Some(tx) = self.redo.back() else {
            return Ok(None);
        };

        // Forward application reverses the undo sequence: each record's `range_start`
        // already reflects prior records in ascending order.
        let mut expected = buffer.rev();
        for rec in &tx.edits {
            let end = ByteOffset(
                rec.range_start
                    .0
                    .saturating_add(rec.deleted_text.len() as u64),
            );
            let forward = TextEdit {
                range: rec.range_start..end,
                replacement: rec.inserted_text.clone(),
            };
            expected = buffer.apply_batch(expected, &[forward])?;
        }

        let Some(tx) = self.redo.pop_back() else {
            return Ok(None);
        };
        self.redo_bytes = self.redo_bytes.saturating_sub(tx.byte_footprint);
        let cursors = tx.cursors_after.clone();
        self.undo_bytes = self.undo_bytes.saturating_add(tx.byte_footprint);
        self.undo.push_back(tx);
        self.evict_undo_over_limit();
        Ok(Some(cursors))
    }

    /// Marks `rev` as the latest saved buffer revision.
    pub fn mark_saved(&mut self, rev: BufferRev) {
        self.saved_rev = rev;
    }

    /// Returns the last saved buffer revision.
    pub const fn saved_rev(&self) -> BufferRev {
        self.saved_rev
    }

    /// Returns `true` when `current_rev` differs from the last saved revision.
    pub const fn is_dirty(&self, current_rev: BufferRev) -> bool {
        current_rev.0 != self.saved_rev.0
    }

    /// Returns `true` when at least one undo transaction exists.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Returns `true` when at least one redo transaction exists.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Returns the number of undo transactions retained.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Returns the number of redo transactions retained.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Returns total bytes tracked in the undo stack.
    pub const fn undo_bytes(&self) -> usize {
        self.undo_bytes
    }

    /// Returns total bytes tracked in the redo stack.
    pub const fn redo_bytes(&self) -> usize {
        self.redo_bytes
    }

    /// Clears all undo and redo entries.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.undo_bytes = 0;
        self.redo_bytes = 0;
    }

    fn evict_undo_over_limit(&mut self) {
        while self.undo.len() > self.max_groups
            || (self.undo.len() > 1 && self.undo_bytes > self.max_bytes)
        {
            if let Some(dropped) = self.undo.pop_front() {
                self.undo_bytes = self.undo_bytes.saturating_sub(dropped.byte_footprint);
            } else {
                break;
            }
        }
    }
}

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
