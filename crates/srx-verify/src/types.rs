//! Normative `srx-verify` data structures and traits (`specs/verify.md` Sections 2.1 and 2.4).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::{
    AssuranceRank, Bucket, ByteSpan, ChangeId, ContentDigest, Disposition, EvidenceTier,
    IdempotencyKey, Oid, Sha384Digest, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Failure cause tag for eval scoring and defect attribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FailureAttribution {
    CodeDefect,
    SpecDefect,
    OracleDefect,
    SandboxFault,
    ToolchainFault,
    PolicyDenied,
    NotApplicable,
}

/// Deterministic content-addressed cache key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheKey {
    pub tree_sha384: Sha384Digest,
    pub tool_id: String,
    pub tool_version: String,
    pub rule_pack_sha256: [u8; 32],
    pub lane_config_sha256: [u8; 32],
}

impl CacheKey {
    /// Computes canonical length-prefixed SHA-256 cache digest (`specs/verify.md` §3.1).
    pub fn digest_sha256(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(b"srx.verify.cache/v1\0");
        hasher.update((self.tree_sha384.0.len() as u32).to_be_bytes());
        hasher.update(self.tree_sha384.0);
        hasher.update((self.tool_id.len() as u32).to_be_bytes());
        hasher.update(self.tool_id.as_bytes());
        hasher.update((self.tool_version.len() as u32).to_be_bytes());
        hasher.update(self.tool_version.as_bytes());
        hasher.update((self.rule_pack_sha256.len() as u32).to_be_bytes());
        hasher.update(self.rule_pack_sha256);
        hasher.update((self.lane_config_sha256.len() as u32).to_be_bytes());
        hasher.update(self.lane_config_sha256);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        out
    }
}

/// Structured finding attached to a [`VerifyReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationFinding {
    pub rule_id: String,
    pub bucket: Bucket,
    pub evidence_tier: EvidenceTier,
    pub assurance_rank: AssuranceRank,
    pub attribution: FailureAttribution,
    pub path: String,
    pub span: ByteSpan,
    pub message: String,
    pub replay_token: Option<String>,
}

/// Extended `srx-verify` report wrapping the canonical [`VerificationEnvelope`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyReport {
    pub envelope: VerificationEnvelope,
    pub lane: VerifyLane,
    pub assurance_rank: AssuranceRank,
    pub disposition: Disposition,
    pub attribution: FailureAttribution,
    pub cache_key: CacheKey,
    pub recorded_ns: i64,
    pub replay_tokens: Vec<String>,
    pub findings: Vec<VerificationFinding>,
    pub metadata: BTreeMap<String, String>,
}

/// Result of a `two-halves` liveness self-test on one detector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LivenessReport {
    pub detector_id: String,
    pub clean_twin_passed: bool,
    pub planted_positive_caught: bool,
    pub matched_rule_id: Option<String>,
    pub inert_code: Option<String>,
}

/// Request sent to a [`VerifierBackend`] implementation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyRequest {
    pub change_id: ChangeId,
    pub tree_oid: Oid,
    pub lane: VerifyLane,
    pub worktree_root: String,
    pub changed_paths: Vec<String>,
    pub eval_utc: String,
    pub timeout_ms: u64,
    pub rlimit: Option<u64>,
}

/// Common trait behind every `Foundation`, `Supersede`, and `Interop` verifier backend.
pub trait VerifierBackend: Send + Sync {
    fn tool_id(&self) -> &str;
    fn tool_version(&self) -> &str;
    fn lane(&self) -> VerifyLane;
    fn bucket(&self) -> Bucket;
    fn run_liveness(&self) -> Result<LivenessReport, VerifyError>;
    fn execute(&self, req: &VerifyRequest) -> Result<VerifyReport, VerifyError>;
}

/// Wrapper trait isolating structural AST rule engines (e.g. `ast-grep-core`) from callers.
pub trait StructuralRuleEngine: Send + Sync {
    fn engine_version(&self) -> &str;
    fn scan_file(
        &self,
        lang: &str,
        rel_path: &str,
        content: &[u8],
        rule_pack_sha256: [u8; 32],
    ) -> Result<Vec<VerificationFinding>, VerifyError>;
}

/// Structured error returned by `srx-verify`.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum VerifyError {
    #[error("policy denied: {0}")]
    PolicyDenied(String),
    #[error("sandbox violation: {0}")]
    SandboxViolation(String),
    #[error("detector failed liveness self-test: {0}")]
    InertDetector(String),
    #[error("verification timed out after {0} ms")]
    Timeout(u64),
    #[error("io failure: {0}")]
    Io(String),
    #[error("invalid verification input: {0}")]
    InvalidInput(String),
}

/// Hard diff-scope ceiling evaluated before PR draft (`W-04`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiffScopeCeiling {
    pub max_files: u32,
    pub max_changed_lines: u32,
    pub forbidden_globs: Vec<String>,
    pub protected_paths: Vec<String>,
}

/// Outcome of [`DiffScopeCeiling`] evaluation on one task diff (`W-04`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiffScopeVerdict {
    pub status: VerificationStatus,
    pub disposition: Disposition,
    pub changed_files: u32,
    pub changed_lines: u32,
    pub matched_forbidden: Vec<String>,
    pub matched_protected: Vec<String>,
    pub evaluated_ns: i64,
}

/// AST assertion-balance gate configuration (`W-05`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssertionBalanceGate {
    pub rule_pack_sha256: [u8; 32],
    pub blocked_patterns: Vec<String>,
    pub enforce_per_file_floor: bool,
}

/// Per-file assertion delta across base and candidate AST trees (`W-05`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileAssertionDelta {
    pub rel_path: String,
    pub before_assertions: u32,
    pub after_assertions: u32,
    pub blocked_hits: Vec<String>,
}

/// Paired fixture contract for defect-to-rule promotion and liveness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixturePair {
    pub rule_id: String,
    pub planted_positive_path: String,
    pub clean_twin_path: String,
    pub expected_code: String,
}

/// Single open row in `DEFERRED.md` honesty register.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeferredEntry {
    pub id: String,
    pub spec_ref: String,
    pub enforced_by: Option<String>,
    pub rationale: String,
}

/// Non-Cargo SBOM inventory record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NonCargoComponent {
    pub name: String,
    pub version: String,
    pub spdx_license: String,
    pub artifact_sha256: [u8; 32],
    pub origin: String,
    pub forbidden_symbols_checked: bool,
}

/// Anti-rollback `TrustRoot` enforcing monotonic version and SoD quorum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustRoot {
    pub version: u64,
    pub not_before_ns: i64,
    pub expires_ns: i64,
    pub quorum_m: u16,
    pub signers: Vec<TrustRootSigner>,
    pub revoked_key_ids: BTreeSet<String>,
}

/// Authorized signer entry inside a [`TrustRoot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustRootSigner {
    pub key_id: String,
    pub principal_nfc: String,
    pub public_key_bytes: Vec<u8>,
}

/// Verified immutable attestation record mirrored into `srx-audit.db`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttestationRecord {
    pub artifact_sha256: [u8; 32],
    pub predicate_type: String,
    pub signer_identity: String,
    pub trust_root_version: u64,
    pub verified_ns: i64,
    pub eval_utc: String,
    pub offline_verified: bool,
}

/// Supply-chain verification error (`specs/verify.md` Section 2.3).
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SupplyChainError {
    #[error("trust root rollback detected: seen {seen}, got {got}")]
    RollbackDetected { seen: u64, got: u64 },
    #[error("trust root expired: {0}")]
    ExpiredTrustRoot(String),
    #[error("separation-of-duties violation: {0}")]
    SodViolation(String),
    #[error("revoked signer key: {0}")]
    RevokedSigner(String),
    #[error("network access forbidden in Airgap-Local mode")]
    NetworkForbiddenInAirgap,
    #[error("signature verification failed: {0}")]
    SignatureInvalid(String),
    #[error("replay nonce detected: {0}")]
    ReplayDetected(String),
    #[error("forbidden license detected: {0}")]
    ForbiddenLicense(String),
}

/// Summary of an optional mutation-testing pass in `VerifyLane::Lane2` (`W-06`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MutationReport {
    pub change_id: ChangeId,
    pub tree_oid: Oid,
    pub total_mutants: u32,
    pub killed_mutants: u32,
    pub survived_mutants: u32,
    pub survived_ids: Vec<String>,
    pub assurance_rank: AssuranceRank,
    pub recorded_ns: i64,
}

/// Optional mutation-testing hook executed in `VerifyLane::Lane2` (`W-06`).
pub trait MutationRunner: Send + Sync {
    fn lane(&self) -> VerifyLane {
        VerifyLane::Lane2
    }

    fn run_mutations(
        &self,
        req: &VerifyRequest,
        target_paths: &[String],
    ) -> Result<MutationReport, VerifyError>;
}

/// Expand-contract database migration check run before approval (`W-10`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationCheck {
    pub idempotency_key: IdempotencyKey,
    pub change_id: ChangeId,
    pub base_digest: ContentDigest,
    pub candidate_digest: ContentDigest,
    pub migration_paths: Vec<String>,
    pub allow_destructive_drop: bool,
}

/// Replay verdict from ephemeral `DbBranchProvider` clones (`W-10`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationCheckResult {
    pub forward_ok: bool,
    pub backward_compat_ok: bool,
    pub destructive_drops_found: Vec<String>,
    pub envelope: VerificationEnvelope,
    pub disposition: Disposition,
    pub checked_ns: i64,
}
