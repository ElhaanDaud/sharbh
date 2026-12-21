#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Offline self-refine worker backed by `Bucket D` verification and `srx-oracle` (`FF-040`).

pub mod budget;
pub mod ledger;
pub mod redact;
pub mod worker;

pub use budget::{
    DreamBudget, DreamBudgetTracker, DreamError, MAX_DREAM_ORACLE_PROBES_CAP, MAX_DREAM_ROUNDS_CAP,
    MAX_DREAM_STALL_CAP, MAX_DREAM_TOKENS_CAP, MAX_DREAM_WALL_MS_CAP, MAX_SCORE_MILLI, StopReason,
};
pub use ledger::{DreamJournalRecord, DreamLedger, DreamRecoveryState, MAX_DREAM_LEDGER_BYTES};
pub use redact::{
    CandidateProposal, FORBIDDEN_PROMPT_KEYS, MAX_CANDIDATE_ID_BYTES, MAX_DIFF_SUMMARY_BYTES,
    MAX_METADATA_ENTRIES, MAX_METADATA_KEY_BYTES, MAX_METADATA_VALUE_BYTES, compute_prompt_digest,
    sanitize_proposal_for_admission,
};
pub use worker::{
    CandidateProposer, DeterministicVerifier, DreamRunConfig, DreamRunSummary, DreamWorker,
    RoundContext,
};
