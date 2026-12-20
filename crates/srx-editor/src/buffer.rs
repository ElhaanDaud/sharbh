//! Typed coordinate newtypes, `ropey 1.6.x` `TextBuffer`, encoding/BOM preservation,
//! ephemeral IME preedit, grapheme stepping, and `HostSync` tracking (`ADR-0004`, `INV-SURF-03`).

use ropey::Rope;
use serde::{Deserialize, Serialize};
use srx_proto::{BufferRev, ByteOffset, ByteSpan, CharOffset, Utf16UnitOffset};
use std::ops::Range;
use thiserror::Error;
use unicode_segmentation::UnicodeSegmentation;

const UTF8_BOM: &[u8; 3] = b"\xEF\xBB\xBF";

/// Single byte-addressed replacement edit (`specs/surfaces.md` Section 2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<ByteOffset>,
    pub replacement: String,
}

/// Cursor selection tracked in scalar `CharOffset` coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorSelection {
    pub anchor: CharOffset,
    pub head: CharOffset,
    pub preferred_col: Option<u32>,
}

/// Multi-cursor state with primary index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiCursorState {
    pub primary: usize,
    pub selections: Vec<CursorSelection>,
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
    #[error("batch contains overlapping text edits")]
    OverlappingEdits,
    #[error("buffer is read-only")]
    ReadOnlyBuffer,
    #[error("checkpoint digest mismatch")]
    CorruptCheckpoint,
}

/// Line ending format preserved on save (`FF-124`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum LineEnding {
    #[default]
    Lf,
    Crlf,
}

/// Encoding and line-ending metadata captured on file open (`FF-124`).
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

/// Edit-before-query sync tracker for LSP/search coherence (`FF-124`).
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

    /// Marks the buffer synchronized before issuing a host query.
    ///
    /// Returns `true` if a flush was required.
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

    fn validate_span(&self, span: ByteSpan) -> Result<(), BufferError>;
    fn slice_utf8(&self, range: Range<ByteOffset>) -> Result<String, BufferError>;
    fn apply_batch(
        &mut self,
        expected: BufferRev,
        edits: &[TextEdit],
    ) -> Result<BufferRev, BufferError>;
}

/// Pure-Rust `TextBuffer` backed by `ropey::Rope` (`1.6.x`).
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

    /// Creates a buffer from a UTF-8 string slice, detecting CRLF vs LF.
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

    /// Creates a buffer from raw bytes, detecting and stripping a UTF-8 BOM while remembering it.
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

    /// Serializes the buffer back to bytes, re-attaching a UTF-8 BOM when present on open.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out =
            Vec::with_capacity(self.rope.len_bytes() + if self.encoding.utf8_bom { 3 } else { 0 });
        if self.encoding.utf8_bom {
            out.extend_from_slice(UTF8_BOM);
        }
        for chunk in self.rope.chunks() {
            out.extend_from_slice(chunk.as_bytes());
        }
        out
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

    /// Flushes `HostSync` state before issuing an LSP or search query.
    pub fn flush_host_sync(&mut self) -> bool {
        self.host_sync.flush_for_query(self.rev)
    }

    /// Captures a rollback checkpoint containing the current revision and BLAKE3 digest.
    pub fn checkpoint(&self) -> Result<FileTurnCheckpoint, BufferError> {
        let snapshot = self.slice_utf8(ByteOffset(0)..self.len_bytes())?;
        let digest = *blake3::hash(snapshot.as_bytes()).as_bytes();
        Ok(FileTurnCheckpoint {
            rev: self.rev,
            content_digest: digest,
            snapshot,
        })
    }

    /// Restores the buffer to a previously captured checkpoint after verifying its BLAKE3 digest.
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
        let mut step_chars = 1u64;
        for window in [64u64, 256, 1024] {
            let window_end_char = ch.0.saturating_add(window).min(total.0);
            let end_byte = self.char_to_byte(CharOffset(window_end_char))?;
            let slice = self.slice_utf8(start_byte..end_byte)?;
            let count = slice
                .graphemes(true)
                .next()
                .map_or(1u64, |g| g.chars().count() as u64);
            step_chars = count;
            if window_end_char == total.0 || ch.0.saturating_add(count) < window_end_char {
                break;
            }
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
        let mut step_chars = 1u64;
        for window in [64u64, 256, 1024] {
            let window_start_char = ch.0.saturating_sub(window);
            let start_byte = self.char_to_byte(CharOffset(window_start_char))?;
            let slice = self.slice_utf8(start_byte..end_byte)?;
            let count = slice
                .graphemes(true)
                .next_back()
                .map_or(1u64, |g| g.chars().count() as u64);
            step_chars = count;
            if window_start_char == 0 || ch.0.saturating_sub(count) > window_start_char {
                break;
            }
        }
        Ok(CharOffset(ch.0.saturating_sub(step_chars)))
    }

    /// Steps a cursor selection forward (`delta > 0`) or backward (`delta < 0`) by grapheme clusters,
    /// keeping `preferred_col` intact when present.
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

        // Validate every edit before mutating the rope (atomic batch semantics).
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

        // Sort ascending by (start, end) to detect all overlapping ranges and duplicate points.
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
    if text.contains("\r\n") {
        LineEnding::Crlf
    } else {
        LineEnding::Lf
    }
}
