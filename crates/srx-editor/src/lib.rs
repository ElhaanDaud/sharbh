//! Headless pure-Rust rope editor core, typed `ADR-0004` coordinates, modal engine,
//! line diff + `HashAnchoredAnnotation`, incremental `TokenStore`, and search for Sharbh.
//!
//! Zero GPU, windowing, network, `wasmtime`, or `onig` dependencies.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod buffer;
pub mod diff;
pub mod height;
pub mod modal;
pub mod search;
pub mod tokens;

pub use buffer::{
    BufferEncoding, BufferError, CursorSelection, FileTurnCheckpoint, HostSyncState, ImePreedit,
    LineEnding, MultiCursorState, RopeBuffer, TextBuffer, TextEdit,
};
pub use diff::{
    AnnotationAnchorStatus, DiffHunk, DiffLine, DiffOp, DiffReport, HashAnchoredAnnotation,
    MovedLineBlock, compute_buffer_diff, compute_line_blake3_prefix, compute_line_diff,
    reanchor_annotation,
};
pub use height::{FenwickHeightIndex, HeightIndex};
pub use modal::{
    DefaultModalEngine, GhostPredictionState, GotoQuery, HelixSubMode, KeymapMode, LeaderHudEntry,
    ModalEngine, PartialAcceptKind, TabArbitrationPolicy, TabDecision, VimSubMode,
    accept_prediction_partial, arbitrate_tab,
};
pub use search::{FuzzyMatch, GlobPattern, SearchMatch, SearchQuery, score_fuzzy, search_buffer};
pub use srx_proto::{BufferRev, ByteOffset, ByteSpan, CharOffset, Utf16UnitOffset};
pub use tokens::{
    BoundedFallbackHighlighter, DEFAULT_SYNTECT_MAX_LINE_BYTES, DEFAULT_TOKENIZE_BUDGET,
    MirrorText, SyntaxFallback, TokenQuality, TokenSpan, TokenStore,
};
