//! Provides typed coordinate newtypes, `ropey 1.6.x` `TextBuffer`, and encoding/BOM metadata.
//! Supports multi-cursor normalization, ephemeral IME preedit, grapheme steps, and `HostSync`
//! state (`ADR-0004`, `INV-SURF-03`, `FF-041`, `FF-124`).

use ropey::Rope;
use serde::{Deserialize, Serialize};
use srx_proto::{BufferRev, ByteOffset, ByteSpan, CharOffset, Utf16UnitOffset};
use std::ops::Range;
use thiserror::Error;
use unicode_segmentation::UnicodeSegmentation;

const UTF8_BOM: &[u8; 3] = b"\xEF\xBB\xBF";

/// Default upper limit on simultaneous active cursors (`specs/surfaces.md`).
pub const DEFAULT_MULTI_CURSOR_LIMIT: usize = 1_024;

/// Single byte-addressed replacement edit (`specs/surfaces.md` Section 2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<ByteOffset>,
    pub replacement: String,
}

/// Cursor selection in scalar `CharOffset` coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorSelection {
    pub anchor: CharOffset,
    pub head: CharOffset,
    pub preferred_col: Option<u32>,
}

impl CursorSelection {
    /// Creates a collapsed caret selection at `pos`.
    pub const fn caret(pos: CharOffset) -> Self {
        Self {
            anchor: pos,
            head: pos,
            preferred_col: None,
        }
    }

    /// Returns `(start, end)` in ascending scalar `CharOffset` order.
    pub const fn ordered(&self) -> (CharOffset, CharOffset) {
        if self.anchor.0 <= self.head.0 {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }

    /// Returns `true` when `anchor` equals `head`.
    pub const fn is_empty(&self) -> bool {
        self.anchor.0 == self.head.0
    }
}

/// Multi-cursor state with primary index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiCursorState {
    pub primary: usize,
    pub selections: Vec<CursorSelection>,
}

impl MultiCursorState {
    /// Creates a multi-cursor state with one primary selection.
    pub fn new(primary: CursorSelection) -> Self {
        Self {
            primary: 0,
            selections: vec![primary],
        }
    }

    /// Adds a selection and normalizes order, overlaps, and cursor count.
    pub fn add_cursor(&mut self, selection: CursorSelection) {
        self.selections.push(selection);
        self.normalize();
    }

    /// Sorts selections in ascending order, merges overlaps and duplicate carets, and tracks `primary`.
    ///
    /// Adjacent non-empty selections such as `[0, 3)` and `[3, 6)` remain separate.
    pub fn normalize(&mut self) {
        if self.selections.is_empty() {
            self.primary = 0;
            return;
        }
        let clamped_primary = self.primary.min(self.selections.len() - 1);
        let mut tagged: Vec<(CursorSelection, bool)> = self
            .selections
            .drain(..)
            .enumerate()
            .map(|(idx, sel)| (sel, idx == clamped_primary))
            .collect();

        tagged.sort_by_key(|(sel, is_primary)| {
            let (start, end) = sel.ordered();
            (start.0, end.0, !*is_primary)
        });

        let mut merged: Vec<(CursorSelection, bool)> = Vec::with_capacity(tagged.len());
        for (sel, is_primary) in tagged {
            let (cur_start, cur_end) = sel.ordered();
            if let Some((prev, prev_primary)) = merged.last_mut() {
                let (prev_start, prev_end) = prev.ordered();
                let overlaps = cur_start.0 < prev_end.0
                    || (prev_start.0 == prev_end.0 && cur_start.0 == prev_end.0)
                    || (cur_start.0 == cur_end.0 && cur_start.0 == prev_end.0);
                if overlaps {
                    let new_start = CharOffset(prev_start.0.min(cur_start.0));
                    let new_end = CharOffset(prev_end.0.max(cur_end.0));
                    let use_cur_dir = !sel.is_empty() && (is_primary || prev.is_empty());
                    let backward = if use_cur_dir {
                        sel.head.0 < sel.anchor.0
                    } else {
                        prev.head.0 < prev.anchor.0
                    };
                    *prev = if backward {
                        CursorSelection {
                            anchor: new_end,
                            head: new_start,
                            preferred_col: None,
                        }
                    } else {
                        CursorSelection {
                            anchor: new_start,
                            head: new_end,
                            preferred_col: None,
                        }
                    };
                    *prev_primary = *prev_primary || is_primary;
                    continue;
                }
            }
            merged.push((sel, is_primary));
        }

        if merged.len() > DEFAULT_MULTI_CURSOR_LIMIT {
            if let Some(p_idx) = merged.iter().position(|&(_, is_p)| is_p)
                && p_idx >= DEFAULT_MULTI_CURSOR_LIMIT
            {
                merged.swap(0, p_idx);
            }
            merged.truncate(DEFAULT_MULTI_CURSOR_LIMIT);
        }

        let mut new_primary = 0usize;
        self.selections = merged
            .into_iter()
            .enumerate()
            .map(|(idx, (sel, is_primary))| {
                if is_primary {
                    new_primary = idx;
                }
                sel
            })
            .collect();
        self.primary = new_primary;
    }
}

/// Normative buffer errors (`specs/surfaces.md` Section 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BufferError {
    #[error("buffer revision mismatch: expected {expected:?}, actual {actual:?}")]
    RevisionMismatch {
        expected: BufferRev,
        actual: BufferRev,
    },
    #[error("invalid UTF-8 boundary at byte offset {0:?}")]
    InvalidBoundary(ByteOffset),
    #[error("offset {requested} exceeds buffer length {len}")]
    OutOfBounds { requested: u64, len: u64 },
    #[error("batch contains text edits that overlap")]
    OverlappingEdits,
    #[error("buffer is read-only")]
    ReadOnlyBuffer,
    #[error("checkpoint digest mismatch")]
    CorruptCheckpoint,
}

/// Line-ending format that save operations preserve (`FF-124`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum LineEnding {
    #[default]
    Lf,
    Crlf,
}

/// Encoding and line-ending metadata that open operations record (`FF-124`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub struct BufferEncoding {
    pub utf8_bom: bool,
    pub line_ending: LineEnding,
}

/// Ephemeral IME preedit overlay that never mutates `BufferRev` (`VER-SURF-36`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImePreedit {
    pub anchor: CharOffset,
    pub text: String,
    pub cursor_range: Option<(u32, u32)>,
}

/// Pre-edit rollback snapshot (`FileTurnCheckpoint`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTurnCheckpoint {
    pub rev: BufferRev,
    pub content_digest: [u8; 32],
    pub snapshot: String,
}

/// Tracks edits before LSP or search queries (`FF-124`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HostSyncState {
    pub synced_rev: BufferRev,
    pub dirty_since_query: bool,
}

impl HostSyncState {
    /// Marks the buffer dirty after a local edit advances `BufferRev`.
    pub fn record_edit(&mut self, _new_rev: BufferRev) {
        self.dirty_since_query = true;
    }

    /// Marks the buffer synchronized before a host query.
    ///
    /// Returns `true` when the state needed a flush.
    pub fn flush_for_query(&mut self, current_rev: BufferRev) -> bool {
        let needed = self.dirty_since_query || self.synced_rev != current_rev;
        self.synced_rev = current_rev;
        self.dirty_since_query = false;
        needed
    }
}

/// Wrapper trait over `ropey 1.6.x` (`ADR-0004`).
///
/// Zero raw `usize` indices cross this trait boundary.
pub trait TextBuffer: Send + Sync {
    fn rev(&self) -> BufferRev;
    fn len_bytes(&self) -> ByteOffset;
    fn len_chars(&self) -> CharOffset;
    fn len_utf16(&self) -> Utf16UnitOffset;
    fn len_lines(&self) -> u64;

    fn byte_to_char(&self, byte: ByteOffset) -> Result<CharOffset, BufferError>;
    fn char_to_byte(&self, ch: CharOffset) -> Result<ByteOffset, BufferError>;
    fn char_to_utf16(&self, ch: CharOffset) -> Result<Utf16UnitOffset, BufferError>;
    fn utf16_to_char(&self, u16_off: Utf16UnitOffset) -> Result<CharOffset, BufferError>;

    /// Maps a UTF-8 byte offset to its `0`-based LF line index.
    fn byte_to_line(&self, byte: ByteOffset) -> Result<u64, BufferError> {
        let (line, _) = self.byte_to_line_byte_col(byte)?;
        Ok(line)
    }

    /// Maps a UTF-8 byte offset to `(0-based line, UTF-8 byte column from line start)`.
    fn byte_to_line_byte_col(&self, byte: ByteOffset) -> Result<(u64, ByteOffset), BufferError> {
        let prefix = self.slice_utf8(ByteOffset(0)..byte)?;
        let mut line = 0u64;
        let mut col = 0u64;
        for b in prefix.bytes() {
            if b == b'\n' {
                line = line.saturating_add(1);
                col = 0;
            } else {
                col = col.saturating_add(1);
            }
        }
        Ok((line, ByteOffset(col)))
    }

    /// Returns the byte range of `0`-based line `line_idx` with its final `\n` or `\r\n`.
    ///
    /// An empty buffer returns `Some(ByteOffset(0)..ByteOffset(0))` for line `0`.
    fn line_byte_range(&self, line_idx: u64) -> Option<Range<ByteOffset>> {
        let total = self.len_bytes();
        let text = self.slice_utf8(ByteOffset(0)..total).ok()?;
        let mut cur_line = 0u64;
        let mut start = 0u64;
        for (idx, b) in text.bytes().enumerate() {
            if b == b'\n' {
                let end = (idx as u64).saturating_add(1);
                if cur_line == line_idx {
                    return Some(ByteOffset(start)..ByteOffset(end));
                }
                cur_line = cur_line.saturating_add(1);
                start = end;
            }
        }
        if cur_line == line_idx {
            Some(ByteOffset(start)..total)
        } else {
            None
        }
    }

    fn validate_span(&self, span: ByteSpan) -> Result<(), BufferError>;
    fn slice_utf8(&self, range: Range<ByteOffset>) -> Result<String, BufferError>;
    fn apply_batch(
        &mut self,
        expected: BufferRev,
        edits: &[TextEdit],
    ) -> Result<BufferRev, BufferError>;
}

/// Pure-Rust `TextBuffer` that uses `ropey::Rope` (`1.6.x`, LF-only line breaks).
#[derive(Debug, Clone)]
pub struct RopeBuffer {
    rope: Rope,
    rev: BufferRev,
    read_only: bool,
    encoding: BufferEncoding,
    preedit: Option<ImePreedit>,
    host_sync: HostSyncState,
}

impl RopeBuffer {
    /// Creates an empty UTF-8 LF buffer at revision `0`.
    pub fn new() -> Self {
        Self::from_str("")
    }

    /// Creates a buffer from a UTF-8 string slice and detects its line ending.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(text: &str) -> Self {
        let line_ending = detect_line_ending(text);
        Self {
            rope: Rope::from_str(text),
            rev: BufferRev(0),
            read_only: false,
            encoding: BufferEncoding {
                utf8_bom: false,
                line_ending,
            },
            preedit: None,
            host_sync: HostSyncState::default(),
        }
    }

    /// Creates a buffer from raw bytes, strips an initial UTF-8 BOM, and records metadata.
    pub fn from_bytes(raw: &[u8]) -> Result<Self, std::str::Utf8Error> {
        let (utf8_bom, body) = match raw.strip_prefix(UTF8_BOM) {
            Some(rest) => (true, rest),
            None => (false, raw),
        };
        let text = std::str::from_utf8(body)?;
        let line_ending = detect_line_ending(text);
        Ok(Self {
            rope: Rope::from_str(text),
            rev: BufferRev(0),
            read_only: false,
            encoding: BufferEncoding {
                utf8_bom,
                line_ending,
            },
            preedit: None,
            host_sync: HostSyncState::default(),
        })
    }

    /// Serializes the buffer back to bytes with BOM and line-ending normalization.
    ///
    /// Handles chunk boundaries between `\r` and `\n` without duplicate `\r\r\n` bytes.
    /// Keeps standalone `\r` bytes unchanged under `LineEnding::Lf`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let extra_bom = if self.encoding.utf8_bom { 3 } else { 0 };
        let cap = self.rope.len_bytes().saturating_add(extra_bom);
        let mut out = Vec::with_capacity(cap);

        if self.encoding.utf8_bom && !self.starts_with_bom() {
            out.extend_from_slice(UTF8_BOM);
        }

        match self.encoding.line_ending {
            LineEnding::Crlf => {
                let mut prev_cr = false;
                for chunk in self.rope.chunks() {
                    for &b in chunk.as_bytes() {
                        if b == b'\n' {
                            if !prev_cr {
                                out.push(b'\r');
                            }
                            out.push(b'\n');
                            prev_cr = false;
                        } else {
                            out.push(b);
                            prev_cr = b == b'\r';
                        }
                    }
                }
            }
            LineEnding::Lf => {
                let mut pending_cr = false;
                for chunk in self.rope.chunks() {
                    for &b in chunk.as_bytes() {
                        if pending_cr {
                            if b == b'\n' {
                                out.push(b'\n');
                                pending_cr = false;
                                continue;
                            }
                            out.push(b'\r');
                            pending_cr = false;
                        }
                        if b == b'\r' {
                            pending_cr = true;
                        } else {
                            out.push(b);
                        }
                    }
                }
                if pending_cr {
                    out.push(b'\r');
                }
            }
        }

        out
    }

    fn starts_with_bom(&self) -> bool {
        let mut collected = [0u8; 3];
        let mut filled = 0usize;
        for chunk in self.rope.chunks() {
            for &b in chunk.as_bytes() {
                collected[filled] = b;
                filled += 1;
                if filled == 3 {
                    return &collected == UTF8_BOM;
                }
            }
        }
        false
    }

    /// Returns encoding and line-ending metadata.
    pub fn encoding(&self) -> BufferEncoding {
        self.encoding
    }

    /// Sets read-only protection.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    /// Returns whether this buffer rejects edits.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Sets or clears the ephemeral IME preedit overlay without changing `BufferRev`.
    pub fn set_preedit(&mut self, preedit: Option<ImePreedit>) {
        self.preedit = preedit;
    }

    /// Returns the active IME preedit overlay, if any.
    pub fn preedit(&self) -> Option<&ImePreedit> {
        self.preedit.as_ref()
    }

    /// Returns the `HostSync` edit-before-query state.
    pub fn host_sync(&self) -> HostSyncState {
        self.host_sync
    }

    /// Flushes `HostSync` state before an LSP or search query.
    pub fn flush_host_sync(&mut self) -> bool {
        self.host_sync.flush_for_query(self.rev)
    }

    /// Captures a rollback checkpoint with the current revision and BLAKE3 digest.
    pub fn checkpoint(&self) -> Result<FileTurnCheckpoint, BufferError> {
        let snapshot = self.slice_utf8(ByteOffset(0)..self.len_bytes())?;
        let digest = *blake3::hash(snapshot.as_bytes()).as_bytes();
        Ok(FileTurnCheckpoint {
            rev: self.rev,
            content_digest: digest,
            snapshot,
        })
    }

    /// Verifies the checkpoint BLAKE3 digest, then restores the buffer.
    pub fn restore_checkpoint(
        &mut self,
        checkpoint: &FileTurnCheckpoint,
    ) -> Result<BufferRev, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnlyBuffer);
        }
        let actual_digest = *blake3::hash(checkpoint.snapshot.as_bytes()).as_bytes();
        if actual_digest != checkpoint.content_digest {
            return Err(BufferError::CorruptCheckpoint);
        }
        self.rope = Rope::from_str(&checkpoint.snapshot);
        self.rev = BufferRev(self.rev.0.saturating_add(1));
        self.host_sync.record_edit(self.rev);
        Ok(self.rev)
    }

    /// Steps a `CharOffset` forward by one UAX #29 extended grapheme cluster.
    pub fn next_grapheme(&self, ch: CharOffset) -> Result<CharOffset, BufferError> {
        let total = self.len_chars();
        if ch.0 > total.0 {
            return Err(BufferError::OutOfBounds {
                requested: ch.0,
                len: total.0,
            });
        }
        if ch.0 == total.0 {
            return Ok(total);
        }
        let start_byte = self.char_to_byte(ch)?;
        let step_chars;
        let mut window = 64u64;
        loop {
            let window_end_char = ch.0.saturating_add(window).min(total.0);
            let end_byte = self.char_to_byte(CharOffset(window_end_char))?;
            let slice = self.slice_utf8(start_byte..end_byte)?;
            let count = slice
                .graphemes(true)
                .next()
                .map_or(1u64, |g| g.chars().count() as u64);
            if window_end_char == total.0 || ch.0.saturating_add(count) < window_end_char {
                step_chars = count;
                break;
            }
            window = window.saturating_mul(4);
        }
        Ok(CharOffset(ch.0.saturating_add(step_chars).min(total.0)))
    }

    /// Steps a `CharOffset` backward by one UAX #29 extended grapheme cluster.
    pub fn prev_grapheme(&self, ch: CharOffset) -> Result<CharOffset, BufferError> {
        let total = self.len_chars();
        if ch.0 > total.0 {
            return Err(BufferError::OutOfBounds {
                requested: ch.0,
                len: total.0,
            });
        }
        if ch.0 == 0 {
            return Ok(CharOffset(0));
        }
        let end_byte = self.char_to_byte(ch)?;
        let step_chars;
        let mut window = 64u64;
        loop {
            let window_start_char = ch.0.saturating_sub(window);
            let start_byte = self.char_to_byte(CharOffset(window_start_char))?;
            let slice = self.slice_utf8(start_byte..end_byte)?;
            let count = slice
                .graphemes(true)
                .next_back()
                .map_or(1u64, |g| g.chars().count() as u64);
            if window_start_char == 0 || ch.0.saturating_sub(count) > window_start_char {
                step_chars = count;
                break;
            }
            window = window.saturating_mul(4);
        }
        Ok(CharOffset(ch.0.saturating_sub(step_chars)))
    }

    /// Steps a cursor selection by one grapheme cluster and keeps `preferred_col`.
    pub fn step_cursor_grapheme(
        &self,
        mut selection: CursorSelection,
        forward: bool,
        extend: bool,
    ) -> Result<CursorSelection, BufferError> {
        let next = if forward {
            self.next_grapheme(selection.head)?
        } else {
            self.prev_grapheme(selection.head)?
        };
        selection.head = next;
        if !extend {
            selection.anchor = next;
        }
        Ok(selection)
    }

    /// Replaces every selection in `state` atomically with `replacement`.
    ///
    /// Returns the new revision and post-edit carets shifted by character delta.
    pub fn apply_multi_cursor_replace(
        &mut self,
        state: &MultiCursorState,
        replacement: &str,
    ) -> Result<(BufferRev, MultiCursorState), BufferError> {
        let mut normalized = state.clone();
        normalized.normalize();
        if normalized.selections.is_empty() {
            return Ok((self.rev, normalized));
        }

        let mut edits = Vec::with_capacity(normalized.selections.len());
        let mut ordered_chars = Vec::with_capacity(normalized.selections.len());
        for sel in &normalized.selections {
            let (s_char, e_char) = sel.ordered();
            let s_byte = self.char_to_byte(s_char)?;
            let e_byte = self.char_to_byte(e_char)?;
            ordered_chars.push((s_char.0, e_char.0));
            edits.push(TextEdit {
                range: s_byte..e_byte,
                replacement: replacement.to_owned(),
            });
        }

        let new_rev = self.apply_batch(self.rev, &edits)?;

        let repl_chars = replacement.chars().count() as i128;
        let mut delta: i128 = 0;
        let mut updated = Vec::with_capacity(ordered_chars.len());
        for (s_char, e_char) in ordered_chars {
            let removed = (e_char - s_char) as i128;
            let new_pos_i128 = (s_char as i128)
                .saturating_add(delta)
                .saturating_add(repl_chars);
            let new_pos = CharOffset(u64::try_from(new_pos_i128.max(0)).unwrap_or(u64::MAX));
            updated.push(CursorSelection::caret(new_pos));
            delta = delta.saturating_add(repl_chars).saturating_sub(removed);
        }

        let mut out_state = MultiCursorState {
            primary: normalized.primary,
            selections: updated,
        };
        out_state.normalize();
        Ok((new_rev, out_state))
    }

    /// Steps every cursor in `state` by one grapheme cluster and normalizes collisions.
    pub fn step_multi_cursor_grapheme(
        &self,
        state: &MultiCursorState,
        forward: bool,
        extend: bool,
    ) -> Result<MultiCursorState, BufferError> {
        let mut next = Vec::with_capacity(state.selections.len());
        for &sel in &state.selections {
            next.push(self.step_cursor_grapheme(sel, forward, extend)?);
        }
        let mut out = MultiCursorState {
            primary: state.primary,
            selections: next,
        };
        out.normalize();
        Ok(out)
    }

    /// Returns the UTF-8 contents of line `line_idx` (`0`-based), or `None` if out of range.
    pub fn line_utf8(&self, line_idx: u64) -> Option<String> {
        let idx = usize::try_from(line_idx).ok()?;
        if idx >= self.rope.len_lines() {
            return None;
        }
        Some(self.rope.line(idx).to_string())
    }

    fn byte_to_usize(&self, byte: ByteOffset) -> Result<usize, BufferError> {
        let len = self.rope.len_bytes() as u64;
        if byte.0 > len {
            return Err(BufferError::OutOfBounds {
                requested: byte.0,
                len,
            });
        }
        usize::try_from(byte.0).map_err(|_| BufferError::OutOfBounds {
            requested: byte.0,
            len,
        })
    }

    fn char_to_usize(&self, ch: CharOffset) -> Result<usize, BufferError> {
        let len = self.rope.len_chars() as u64;
        if ch.0 > len {
            return Err(BufferError::OutOfBounds {
                requested: ch.0,
                len,
            });
        }
        usize::try_from(ch.0).map_err(|_| BufferError::OutOfBounds {
            requested: ch.0,
            len,
        })
    }

    fn ensure_char_boundary(&self, byte_idx: usize, byte: ByteOffset) -> Result<(), BufferError> {
        if byte_idx == self.rope.len_bytes() || byte_idx == 0 {
            return Ok(());
        }
        let ch = self.rope.byte_to_char(byte_idx);
        if self.rope.char_to_byte(ch) != byte_idx {
            return Err(BufferError::InvalidBoundary(byte));
        }
        Ok(())
    }
}

impl Default for RopeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextBuffer for RopeBuffer {
    fn rev(&self) -> BufferRev {
        self.rev
    }

    fn len_bytes(&self) -> ByteOffset {
        ByteOffset(self.rope.len_bytes() as u64)
    }

    fn len_chars(&self) -> CharOffset {
        CharOffset(self.rope.len_chars() as u64)
    }

    fn len_utf16(&self) -> Utf16UnitOffset {
        Utf16UnitOffset(self.rope.len_utf16_cu() as u64)
    }

    fn len_lines(&self) -> u64 {
        self.rope.len_lines() as u64
    }

    fn byte_to_char(&self, byte: ByteOffset) -> Result<CharOffset, BufferError> {
        let idx = self.byte_to_usize(byte)?;
        self.ensure_char_boundary(idx, byte)?;
        Ok(CharOffset(self.rope.byte_to_char(idx) as u64))
    }

    fn char_to_byte(&self, ch: CharOffset) -> Result<ByteOffset, BufferError> {
        let idx = self.char_to_usize(ch)?;
        Ok(ByteOffset(self.rope.char_to_byte(idx) as u64))
    }

    fn char_to_utf16(&self, ch: CharOffset) -> Result<Utf16UnitOffset, BufferError> {
        let idx = self.char_to_usize(ch)?;
        Ok(Utf16UnitOffset(self.rope.char_to_utf16_cu(idx) as u64))
    }

    fn utf16_to_char(&self, u16_off: Utf16UnitOffset) -> Result<CharOffset, BufferError> {
        let len = self.rope.len_utf16_cu() as u64;
        if u16_off.0 > len {
            return Err(BufferError::OutOfBounds {
                requested: u16_off.0,
                len,
            });
        }
        let idx = usize::try_from(u16_off.0).map_err(|_| BufferError::OutOfBounds {
            requested: u16_off.0,
            len,
        })?;
        Ok(CharOffset(self.rope.utf16_cu_to_char(idx) as u64))
    }

    fn byte_to_line(&self, byte: ByteOffset) -> Result<u64, BufferError> {
        let idx = self.byte_to_usize(byte)?;
        self.ensure_char_boundary(idx, byte)?;
        Ok(self.rope.byte_to_line(idx) as u64)
    }

    fn byte_to_line_byte_col(&self, byte: ByteOffset) -> Result<(u64, ByteOffset), BufferError> {
        let idx = self.byte_to_usize(byte)?;
        self.ensure_char_boundary(idx, byte)?;
        let line = self.rope.byte_to_line(idx);
        let line_start = self.rope.line_to_byte(line);
        Ok((line as u64, ByteOffset((idx - line_start) as u64)))
    }

    fn line_byte_range(&self, line_idx: u64) -> Option<Range<ByteOffset>> {
        let idx = usize::try_from(line_idx).ok()?;
        let total_lines = self.rope.len_lines();
        if idx >= total_lines {
            return None;
        }
        let start = self.rope.line_to_byte(idx);
        let end = if idx + 1 < total_lines {
            self.rope.line_to_byte(idx + 1)
        } else {
            self.rope.len_bytes()
        };
        Some(ByteOffset(start as u64)..ByteOffset(end as u64))
    }

    fn validate_span(&self, span: ByteSpan) -> Result<(), BufferError> {
        if span.rev != self.rev {
            return Err(BufferError::RevisionMismatch {
                expected: span.rev,
                actual: self.rev,
            });
        }
        if !span.is_valid() {
            return Err(BufferError::OutOfBounds {
                requested: span.start.0,
                len: span.end.0,
            });
        }
        let s = self.byte_to_usize(span.start)?;
        let e = self.byte_to_usize(span.end)?;
        self.ensure_char_boundary(s, span.start)?;
        self.ensure_char_boundary(e, span.end)?;
        Ok(())
    }

    fn slice_utf8(&self, range: Range<ByteOffset>) -> Result<String, BufferError> {
        if range.start.0 > range.end.0 {
            return Err(BufferError::OutOfBounds {
                requested: range.start.0,
                len: range.end.0,
            });
        }
        let s = self.byte_to_usize(range.start)?;
        let e = self.byte_to_usize(range.end)?;
        self.ensure_char_boundary(s, range.start)?;
        self.ensure_char_boundary(e, range.end)?;
        let sc = self.rope.byte_to_char(s);
        let ec = self.rope.byte_to_char(e);
        Ok(self.rope.slice(sc..ec).to_string())
    }

    fn apply_batch(
        &mut self,
        expected: BufferRev,
        edits: &[TextEdit],
    ) -> Result<BufferRev, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnlyBuffer);
        }
        if expected != self.rev {
            return Err(BufferError::RevisionMismatch {
                expected,
                actual: self.rev,
            });
        }
        if edits.is_empty() {
            return Ok(self.rev);
        }

        // Validate each edit before any rope mutation (atomic batch semantics).
        let mut resolved: Vec<(usize, usize, &str)> = Vec::with_capacity(edits.len());
        for edit in edits {
            if edit.range.start.0 > edit.range.end.0 {
                return Err(BufferError::OutOfBounds {
                    requested: edit.range.start.0,
                    len: edit.range.end.0,
                });
            }
            let s = self.byte_to_usize(edit.range.start)?;
            let e = self.byte_to_usize(edit.range.end)?;
            self.ensure_char_boundary(s, edit.range.start)?;
            self.ensure_char_boundary(e, edit.range.end)?;
            resolved.push((s, e, edit.replacement.as_str()));
        }

        // Sort by (start, end) to find overlaps and duplicate points.
        resolved.sort_by_key(|&(s, e, _)| (s, e));
        for pair in resolved.windows(2) {
            let (s1, e1, _) = pair[0];
            let (s2, e2, _) = pair[1];
            if s1 == s2 && e1 == e2 && s1 == e1 {
                return Err(BufferError::OverlappingEdits);
            }
            if s2 < e1 {
                return Err(BufferError::OverlappingEdits);
            }
        }

        // Apply in descending byte order so earlier coordinates remain valid.
        for &(s, e, replacement) in resolved.iter().rev() {
            let sc = self.rope.byte_to_char(s);
            let ec = self.rope.byte_to_char(e);
            if sc < ec {
                self.rope.remove(sc..ec);
            }
            if !replacement.is_empty() {
                self.rope.insert(sc, replacement);
            }
        }

        self.rev = BufferRev(self.rev.0.saturating_add(1));
        self.host_sync.record_edit(self.rev);
        Ok(self.rev)
    }
}

fn detect_line_ending(text: &str) -> LineEnding {
    let bytes = text.as_bytes();
    if let Some(nl_idx) = bytes.iter().position(|&b| b == b'\n')
        && nl_idx > 0
        && bytes[nl_idx - 1] == b'\r'
    {
        return LineEnding::Crlf;
    }
    LineEnding::Lf
}
