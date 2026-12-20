//! `TokenStore` with `min_quality` merging, incremental edit shifting, `MirrorText`,
//! bounded fallback syntax highlighting (`INV-SURF-15`), and native `tree-sitter` bridge
//! (zero `wasmtime`, zero `onig`).

use crate::buffer::{BufferError, TextBuffer, TextEdit};
use srx_proto::{BufferRev, ByteOffset};
use std::ops::Range;
use std::time::{Duration, Instant};

/// Default line byte cap for fallback DFA syntax highlighting (`INV-SURF-15`).
pub const DEFAULT_SYNTECT_MAX_LINE_BYTES: usize = 4_096;

/// Default incremental tokenization time slice (`1 ms`, RSCode `TokenStore` pattern).
pub const DEFAULT_TOKENIZE_BUDGET: Duration = Duration::from_micros(1_000);

/// Optional MIT fallback highlighter trait (`specs/surfaces.md` Section 2.1).
pub trait SyntaxFallback: Send + Sync {
    fn supports_extension(&self, ext: &str) -> bool;
    fn highlight_line(
        &self,
        line_idx: u64,
        text: &str,
        max_line_bytes: usize,
    ) -> Vec<(Range<ByteOffset>, String)>;
}

/// Bounded fallback highlighter that skips minified lines above `max_line_bytes` (`INV-SURF-15`).
#[derive(Debug, Clone)]
pub struct BoundedFallbackHighlighter {
    pub max_line_bytes: usize,
}

impl Default for BoundedFallbackHighlighter {
    fn default() -> Self {
        Self {
            max_line_bytes: DEFAULT_SYNTECT_MAX_LINE_BYTES,
        }
    }
}

impl SyntaxFallback for BoundedFallbackHighlighter {
    fn supports_extension(&self, ext: &str) -> bool {
        matches!(
            ext,
            "txt" | "md" | "rs" | "toml" | "json" | "js" | "ts" | "py"
        )
    }

    fn highlight_line(
        &self,
        _line_idx: u64,
        text: &str,
        max_line_bytes: usize,
    ) -> Vec<(Range<ByteOffset>, String)> {
        let cap = self.max_line_bytes.min(max_line_bytes);
        if text.len() > cap || text.is_empty() {
            return Vec::new();
        }
        // Lightweight keyword/comment scanner that stays linear and bounded.
        let trimmed = text.trim_start();
        if trimmed.starts_with("//") || trimmed.starts_with('#') {
            let lead = text.len() - trimmed.len();
            return vec![(
                ByteOffset(lead as u64)..ByteOffset(text.len() as u64),
                "comment".to_owned(),
            )];
        }
        let mut out = Vec::new();
        let mut idx = 0usize;
        let bytes = text.as_bytes();
        while idx < bytes.len() {
            if bytes[idx].is_ascii_alphabetic() || bytes[idx] == b'_' {
                let start = idx;
                while idx < bytes.len()
                    && (bytes[idx].is_ascii_alphanumeric() || bytes[idx] == b'_')
                {
                    idx += 1;
                }
                let word = &text[start..idx];
                if matches!(
                    word,
                    "fn" | "let" | "mut" | "pub" | "struct" | "enum" | "impl" | "return" | "def"
                ) {
                    out.push((
                        ByteOffset(start as u64)..ByteOffset(idx as u64),
                        "keyword".to_owned(),
                    ));
                }
            } else {
                idx += 1;
            }
        }
        out
    }
}

/// Token provenance quality rank for `min_quality` arbitration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum TokenQuality {
    Heuristic = 1,
    TreeSitter = 2,
    Semantic = 3,
}

/// Byte-addressed syntax token span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenSpan {
    pub range: Range<ByteOffset>,
    pub scope_id: u16,
    pub quality: TokenQuality,
}

/// Snapshot mirror of a [`TextBuffer`] tied to one `BufferRev`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirrorText {
    pub rev: BufferRev,
    pub text: String,
}

impl MirrorText {
    /// Captures a contiguous UTF-8 mirror snapshot from a `TextBuffer`.
    pub fn from_buffer(buf: &dyn TextBuffer) -> Result<Self, BufferError> {
        let text = buf.slice_utf8(ByteOffset(0)..buf.len_bytes())?;
        Ok(Self {
            rev: buf.rev(),
            text,
        })
    }
}

/// Incremental token store enforcing `min_quality` precedence and byte-offset shifting.
#[derive(Debug, Clone, Default)]
pub struct TokenStore {
    rev: BufferRev,
    tokens: Vec<TokenSpan>,
}

impl TokenStore {
    /// Creates an empty token store at revision `0`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the revision this token store matches.
    pub fn rev(&self) -> BufferRev {
        self.rev
    }

    /// Returns stored token spans in ascending byte order.
    pub fn tokens(&self) -> &[TokenSpan] {
        &self.tokens
    }

    /// Inserts or replaces tokens strictly where `span.quality >= min_quality`.
    pub fn apply_tokens(
        &mut self,
        rev: BufferRev,
        min_quality: TokenQuality,
        incoming: &[TokenSpan],
    ) {
        self.rev = rev;
        for tok in incoming {
            if tok.quality < min_quality || tok.range.start.0 >= tok.range.end.0 {
                continue;
            }
            // Drop any existing lower-or-equal quality tokens overlapping this span.
            self.tokens.retain(|existing| {
                let overlaps = existing.range.start.0 < tok.range.end.0
                    && tok.range.start.0 < existing.range.end.0;
                !overlaps || existing.quality > tok.quality
            });
            let blocked_by_higher = self.tokens.iter().any(|existing| {
                existing.range.start.0 < tok.range.end.0
                    && tok.range.start.0 < existing.range.end.0
                    && existing.quality > tok.quality
            });
            if !blocked_by_higher {
                self.tokens.push(tok.clone());
            }
        }
        self.tokens
            .sort_by_key(|t| (t.range.start.0, t.range.end.0));
    }

    /// Shifts or invalidates stored spans after a single [`TextEdit`].
    pub fn apply_edit(&mut self, new_rev: BufferRev, edit: &TextEdit) {
        let start = edit.range.start.0;
        let old_end = edit.range.end.0;
        if old_end < start {
            return;
        }
        let new_len = edit.replacement.len() as u64;
        let old_len = old_end.saturating_sub(start);

        self.tokens.retain_mut(|tok| {
            if tok.range.end.0 <= start {
                true
            } else if tok.range.start.0 >= old_end {
                tok.range.start.0 = tok
                    .range
                    .start
                    .0
                    .saturating_sub(old_len)
                    .saturating_add(new_len);
                tok.range.end.0 = tok
                    .range
                    .end
                    .0
                    .saturating_sub(old_len)
                    .saturating_add(new_len);
                true
            } else {
                // Span overlaps the edited region; drop for incremental retokenization.
                false
            }
        });
        self.rev = new_rev;
    }

    /// Runs bounded line tokenization on a `MirrorText` snapshot until `budget` elapses.
    ///
    /// Returns the number of lines processed.
    pub fn tokenize_with_budget(
        &mut self,
        mirror: &MirrorText,
        highlighter: &dyn SyntaxFallback,
        start_line: u64,
        max_line_bytes: usize,
        budget: Duration,
    ) -> u64 {
        let started = Instant::now();
        let mut processed = 0u64;
        let mut byte_cursor = 0u64;
        let mut batch = Vec::new();

        for (idx, line) in mirror.text.split('\n').enumerate() {
            let line_no = idx as u64;
            let line_len = line.len() as u64;
            if line_no >= start_line {
                if processed > 0 && started.elapsed() >= budget {
                    break;
                }
                let spans = highlighter.highlight_line(line_no, line, max_line_bytes);
                for (range, _scope) in spans {
                    if range.start.0 >= range.end.0 || range.end.0 > line_len {
                        continue;
                    }
                    batch.push(TokenSpan {
                        range: ByteOffset(byte_cursor.saturating_add(range.start.0))
                            ..ByteOffset(byte_cursor.saturating_add(range.end.0)),
                        scope_id: 1,
                        quality: TokenQuality::Heuristic,
                    });
                }
                processed += 1;
            }
            byte_cursor = byte_cursor.saturating_add(line_len).saturating_add(1);
        }

        if !batch.is_empty() {
            self.apply_tokens(mirror.rev, TokenQuality::Heuristic, &batch);
        } else if processed > 0 {
            self.rev = mirror.rev;
        }
        processed
    }
}

/// Native `tree-sitter` edit-translation bridge (zero `wasmtime`, excluded on `wasm32`).
#[cfg(all(feature = "native-ts", not(target_arch = "wasm32")))]
pub mod native_ts {
    use crate::buffer::{BufferError, TextBuffer, TextEdit};
    use srx_proto::ByteOffset;

    /// Converts a typed [`TextEdit`] into a `tree_sitter::InputEdit` for incremental reparsing.
    pub fn to_input_edit(
        buf: &dyn TextBuffer,
        edit: &TextEdit,
    ) -> Result<tree_sitter::InputEdit, BufferError> {
        let start_byte =
            usize::try_from(edit.range.start.0).map_err(|_| BufferError::OutOfBounds {
                requested: edit.range.start.0,
                len: buf.len_bytes().0,
            })?;
        let old_end_byte =
            usize::try_from(edit.range.end.0).map_err(|_| BufferError::OutOfBounds {
                requested: edit.range.end.0,
                len: buf.len_bytes().0,
            })?;
        let new_end_byte = start_byte.saturating_add(edit.replacement.len());

        let prefix = buf.slice_utf8(ByteOffset(0)..edit.range.start)?;
        let removed = buf.slice_utf8(edit.range.clone())?;
        let start_position = point_after(tree_sitter::Point::new(0, 0), &prefix);
        let old_end_position = point_after(start_position, &removed);
        let new_end_position = point_after(start_position, &edit.replacement);

        Ok(tree_sitter::InputEdit {
            start_byte,
            old_end_byte,
            new_end_byte,
            start_position,
            old_end_position,
            new_end_position,
        })
    }

    fn point_after(mut pt: tree_sitter::Point, text: &str) -> tree_sitter::Point {
        for chunk in text.split_inclusive('\n') {
            if let Some(without_nl) = chunk.strip_suffix('\n') {
                let _ = without_nl;
                pt.row += 1;
                pt.column = 0;
            } else {
                pt.column += chunk.len();
            }
        }
        pt
    }
}
