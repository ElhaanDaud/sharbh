#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `Cedar` policy engine, receipt verification, protected-path guards, and `K-INV-12` secret matcher.

mod engine;
mod paths;
mod report;
mod secrets;

// Canonical shared contracts re-exported from srx-proto (see specs/proto.md).
pub use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, ChangeId, ConfigLayer, ContentDigest,
    DeclassificationReceipt, EgressTier, IdempotencyKey, ReportBoundsError, ReportDraft,
    ReportKind, ReportReceipt, ReportSymptomKind, ReportValidationResult, SandboxTier, SessionId,
    SessionTierOverride, Sha256Digest, SurfaceKind, TrustRank,
};

pub use engine::{
    CEDAR_BASELINE_POLICIES_SRC, CEDAR_SCHEMA_SRC, CedarPolicyEngine,
    MAX_CEDAR_POLICY_SOURCE_BYTES, ParsedCedarPolicyMeta, PolicyContext, PolicyDecision,
    PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict, inspect_cedar_policies,
    verify_declassification_receipt, verify_session_tier_override,
};
pub use paths::is_protected_path;
pub use report::{ReportPolicyError, authorize_report_submission, validate_report_draft};
pub use secrets::{LinearSecretMatcher, PolicySecretBytes, ScrubStatus, SecretMatcher};
