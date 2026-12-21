#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated blind holdout oracle barrier (`srx-oracle`, `specs/pty.md`).

pub mod barrier;
pub mod custody;
pub mod probe;
pub mod store;
pub mod types;

pub use barrier::LocalOracleBarrier;
pub use custody::{
    MAX_CUSTODY_DEPTH, MAX_CUSTODY_FILE_BYTES, MAX_CUSTODY_FILES, MAX_CUSTODY_TOTAL_BYTES,
    walk_tree_custody,
};
pub use probe::{
    BoundedCommandProbe, DEFAULT_PROBE_OUTPUT_BYTES, DEFAULT_PROBE_TIMEOUT_MS, MAX_PROBE_ARG_BYTES,
    MAX_PROBE_ARGS, MAX_PROBE_OUTPUT_BYTES, MAX_PROBE_PROGRAM_BYTES, MAX_PROBE_TIMEOUT_MS,
    MIN_PROBE_OUTPUT_BYTES, classify_exit_code,
};
pub use store::{MAX_RECEIPT_QUERY_LIMIT, ORACLE_V1_DDL, OracleStore};
pub use types::{
    AuditorView, AuthorView, CustodyEntry, EvalUtc, HoldoutProbe, MAX_AUTHOR_VIEW_BYTES,
    OracleBarrier, OracleError, OracleReceipt, ProbeLiveness, ProbeRunOutcome,
    decode_author_view_json,
};
