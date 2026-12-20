//! Typed coordinate offset newtypes (`ADR-0004`).

use serde::{Deserialize, Serialize};

/// UTF-8 byte offset from the start of a text buffer.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct ByteOffset(pub u64);

/// Unicode scalar value (`char`) offset from the start of a text buffer.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct CharOffset(pub u64);

/// UTF-16 code-unit offset for LSP position interoperability.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct Utf16UnitOffset(pub u64);

/// Monotonic buffer revision counter for compare-and-swap edits.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(transparent)]
pub struct BufferRev(pub u64);

/// Typed coordinate span within one buffer revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByteSpan {
    pub start: ByteOffset,
    pub end: ByteOffset,
    pub rev: BufferRev,
}

impl ByteSpan {
    /// Returns true when the span start does not exceed its end.
    pub const fn is_valid(self) -> bool {
        self.start.0 <= self.end.0
    }
}
