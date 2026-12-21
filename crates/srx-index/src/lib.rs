#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hybrid SQLite FTS5 + vector RRF search index, `Codemap`, `CodeGraph`, and LRU LSP pool.

pub mod lsp;
pub mod overlay;
pub mod store;
pub mod types;

pub use lsp::DefaultLspPool;
pub use overlay::{
    GitignoreMatcher, MAX_ACTIVE_WORKTREES, MAX_GITIGNORE_BYTES, MAX_GITIGNORE_RULES,
    MAX_OVERLAY_FILES_PER_WORKTREE, WorktreeOverlayManager, is_excluded_index_path,
    read_file_skeleton_first,
};
pub use store::SqliteSearchIndex;
pub use types::{
    CODE_GRAPH_MAX_INLINE_TOKENS, CanonicalFact, CasSpanStore, CodeGraphQueryKind,
    CodeGraphRequest, CodeGraphResponse, CodemapNode, DEFAULT_LSP_BUDGET_BYTES,
    DEFAULT_MIN_VECTOR_COSINE, GraphCompleteness, INDEX_SCHEMA_VERSION, IndexError, LspPool,
    MAX_CAS_BLOB_BYTES, MAX_GRAPH_TRAVERSAL_NODES, MAX_INDEX_BLOB_BYTES, MAX_LSP_BUDGET_BYTES,
    MAX_LSP_ENTRIES, MAX_SEARCH_LIMIT, RRF_K, SKELETON_LINE_THRESHOLD, SearchHit, SearchIndex,
    SkeletonReadResult, TranscriptImportRecord,
};
