//! Provides a headless rope editor core in pure Rust for Sharbh. Includes typed `ADR-0004`
//! coordinates, a modal engine, line and word diff, `HashAnchoredAnnotation`, incremental
//! `TokenStore`, and search.
//!
//! Contains no GPU, window, network, `wasmtime`, or `onig` dependencies.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod buffer;
pub mod diff;
#[cfg(not(target_arch = "wasm32"))]
pub mod fs_source;
pub mod height;
pub mod modal;
pub mod search;
pub mod tokens;

pub use buffer::{
    BufferEncoding, BufferError, CursorSelection, DEFAULT_MULTI_CURSOR_LIMIT, FileTurnCheckpoint,
    HostSyncState, ImePreedit, LineEnding, MultiCursorState, RopeBuffer, TextBuffer, TextEdit,
};
pub use diff::{
    AnnotationAnchorStatus, DEFAULT_WORD_DIFF_MAX_CELLS, DEFAULT_WORD_DIFF_MAX_LINE_BYTES,
    DiffHunk, DiffLine, DiffOp, DiffReport, HashAnchoredAnnotation, MovedLineBlock,
    WordDiffSegment, compute_buffer_diff, compute_line_blake3_prefix, compute_line_diff,
    compute_word_diff, compute_word_diff_bounded, reanchor_annotation,
};
#[cfg(not(target_arch = "wasm32"))]
pub use fs_source::{DEFAULT_MAX_WALK_DEPTH, FsWorkspaceSource, search_workspace_fs};
pub use height::{FenwickHeightIndex, HeightIndex};
pub use modal::{
    DefaultModalEngine, GhostPredictionState, GotoQuery, HelixSubMode, KeymapMode, LeaderHudEntry,
    ModalEngine, PartialAcceptKind, TabArbitrationPolicy, TabDecision, VimSubMode,
    accept_prediction_partial, arbitrate_tab,
};
pub use search::{
    BINARY_SNIFF_BYTES, FuzzyMatch, GitIgnoreRules, GlobFilterSet, GlobPattern,
    InMemoryWorkspaceSource, MAX_GITIGNORE_BYTES, MAX_GITIGNORE_RULES_PER_FILE,
    MAX_GITIGNORE_TOTAL_RULES, MAX_GLOB_PATTERN_BYTES, MAX_SEARCH_PREVIEW_BYTES, SearchMatch,
    SearchQuery, WorkspaceCandidate, WorkspaceEntry, WorkspaceFileRead, WorkspaceSearchConfig,
    WorkspaceSearchError, WorkspaceSearchMatch, WorkspaceSearchReport, WorkspaceSearchSource,
    WorkspaceSearchStats, WorkspaceWalkResult, is_likely_binary, score_fuzzy, search_buffer,
    search_workspace_entries, search_workspace_source,
};
pub use srx_proto::{BufferRev, ByteOffset, ByteSpan, CharOffset, Utf16UnitOffset};
pub use tokens::{
    BoundedFallbackHighlighter, DEFAULT_SYNTECT_MAX_LINE_BYTES, DEFAULT_TOKENIZE_BUDGET,
    MirrorText, SyntaxFallback, SyntaxNodeSpan, TokenQuality, TokenSpan, TokenStore,
    TokenizeCursor, extract_syntax_tokens, scope_id_for_name,
};
