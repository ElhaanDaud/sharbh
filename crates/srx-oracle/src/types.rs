//! Normative `srx-oracle` wire and barrier contracts (`specs/pty.md` Section 2.6).

use serde::{Deserialize, Serialize};
use srx_proto::{Bucket, Sha256Digest, Sha384Digest, VerificationEnvelope};
use std::path::Path;
use thiserror::Error;

/// Explicit RFC 3339 UTC timestamp supplied by callers (zero ambient clock reads inside verifiers).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EvalUtc(pub String);

impl EvalUtc {
    /// Returns true if the timestamp is non-empty and ends in UTC `Z`.
    pub fn is_valid_utc(&self) -> bool {
        !self.0.is_empty() && self.0.ends_with('Z') && self.0.len() >= 11
    }
}

/// Author-submitted view sent across the barrier into `srx-oracle`.
///
/// Rejects unknown fields so injected holdout overrides fail at decode time.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorView {
    pub run_id: [u8; 16],
    pub task_id: String,
    pub candidate_bundle_sha256: Sha256Digest,
    pub candidate_tree_sha384: Sha384Digest,
    pub eval_utc: EvalUtc,
    pub requested_suite_id: String,
}

/// Decodes an [`AuthorView`] strictly, rejecting any unknown or injected fields.
pub fn decode_author_view_json(bytes: &[u8]) -> Result<AuthorView, OracleError> {
    serde_json::from_slice::<AuthorView>(bytes).map_err(|_| OracleError::BarrierSchemaViolation)
}

/// Public verdict view returned from `srx-oracle` to `srx-agent`.
///
/// Omits holdout paths, raw stdout/stderr, and assertion source.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditorView {
    pub run_id: [u8; 16],
    pub receipt_id: [u8; 16],
    pub suite_id: String,
    pub bucket: Bucket,
    pub envelope: VerificationEnvelope,
    pub read_only_verified: bool,
    pub probes_remaining: u32,
    pub pre_tree_sha384: Sha384Digest,
    pub post_tree_sha384: Sha384Digest,
}

/// Descriptor-pinned file custody record built with `O_RDONLY | O_NOFOLLOW`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustodyEntry {
    pub rel_path: String,
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime_ns: i64,
    pub sha384: Sha384Digest,
}

/// Immutable receipt mirrored idempotently from `srx-oracle.db` to `srx-audit.db`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OracleReceipt {
    pub receipt_id: [u8; 16],
    pub run_id: [u8; 16],
    pub suite_id: String,
    pub pre_tree_sha384: Sha384Digest,
    pub post_tree_sha384: Sha384Digest,
    pub read_only_verified: bool,
    pub bucket: Bucket,
    pub envelope: VerificationEnvelope,
    pub probes_consumed_total: u32,
    pub probes_remaining: u32,
    pub recorded_ns: i64,
    pub eval_utc: EvalUtc,
}

/// Two-halves liveness result reported by a [`HoldoutProbe`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeLiveness {
    pub detector_id: String,
    pub detector_version: String,
    pub clean_control_ok: bool,
    pub planted_positive_ok: bool,
}

/// Result returned by a [`HoldoutProbe`] execution against a read-only candidate tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeRunOutcome {
    pub bucket: Bucket,
    pub envelope: VerificationEnvelope,
}

/// Internal holdout probe executed by [`crate::LocalOracleBarrier`].
pub trait HoldoutProbe: Send + Sync + 'static {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError>;
    fn run_probe(
        &self,
        target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError>;
}

/// Core trait implemented by `srx-oracle` inside its isolated namespace.
pub trait OracleBarrier: Send + Sync + 'static {
    /// Verifies bundle custody, decrements probe cap, runs RO probe, returns [`AuditorView`].
    fn evaluate(&self, view: AuthorView) -> Result<AuditorView, OracleError>;

    /// Lists unmirrored receipts for idempotent replication to `srx-audit.db`.
    fn pending_receipts(&self, limit: usize) -> Result<Vec<OracleReceipt>, OracleError>;

    /// Marks receipts mirrored after `srx-audit.db` commits the row chain.
    fn ack_receipts(&self, receipt_ids: &[[u8; 16]]) -> Result<(), OracleError>;
}

/// Structured error codes returned by `srx-oracle`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Error)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum OracleError {
    #[error("probe budget exhausted for suite {suite_id}")]
    ProbeBudgetExhausted { suite_id: String },
    #[error("symlink or non-regular file rejected during custody walk: {rel_path}")]
    CustodySymlinkRejected { rel_path: String },
    #[error("target tree mutated during read-only probe")]
    ReadOnlyViolation,
    #[error("unknown or extra field rejected by barrier schema")]
    BarrierSchemaViolation,
    #[error("two-halves detector self-test failed: {detector_id}")]
    DetectorInert { detector_id: String },
    #[error("namespace isolation check failed: {reason}")]
    IsolationCheckFailed { reason: String },
}
