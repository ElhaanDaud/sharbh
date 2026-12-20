#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated blind holdout oracle barrier (`srx-oracle`, `specs/pty.md`).

pub mod barrier;
pub mod custody;
pub mod store;
pub mod types;

pub use barrier::LocalOracleBarrier;
pub use custody::walk_tree_custody;
pub use store::{ORACLE_V1_DDL, OracleStore};
pub use types::{
    AuditorView, AuthorView, CustodyEntry, EvalUtc, HoldoutProbe, OracleBarrier, OracleError,
    OracleReceipt, ProbeLiveness, ProbeRunOutcome, decode_author_view_json,
};
