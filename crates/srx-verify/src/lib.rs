#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust risk-tiered verification lanes and soundness controls (`srx-verify`).

pub mod dsse;
pub mod engine;
pub mod gates;
pub mod lattice;
pub mod types;

pub use dsse::{
    DsseEnvelope, DsseSignature, IN_TOTO_DSSE_PAYLOAD_TYPE, IN_TOTO_STATEMENT_V1, InTotoStatement,
    InTotoSubject, MAX_DSSE_PAYLOAD_BYTES, MAX_DSSE_SIGNATURES, MAX_REPLAY_NONCES,
    NonceReplayStore, OFFLINE_BUNDLE_SCHEMA_VERSION, OfflineProofBundle,
    SHARBH_VERIFY_PREDICATE_V1, VerificationPredicate, decode_base64_strict, dsse_pae,
    encode_base64, export_offline_proof_bundle, export_offline_proof_bundle_json,
    verify_offline_proof_bundle, verify_offline_proof_bundle_json,
};
pub use engine::{
    MAX_VERIFY_CACHE_ENTRIES, MAX_VERIFY_PATHS, SteLintBackend, VerifyCache, VerifyScheduler,
    hash_confined_tree_sha384, is_valid_rfc3339_utc,
};
pub use gates::{
    MAX_PROMOTION_SIGNATURES, RulePromotionTracker, evaluate_assertion_balance,
    evaluate_diff_scope, verify_trust_root,
};
pub use lattice::{
    compute_disposition, enforce_bucket_cap, is_transient_unknown, verify_override_allowed,
};
pub use types::{
    AssertionBalanceGate, AttestationRecord, CacheKey, DeferredEntry, DiffScopeCeiling,
    DiffScopeVerdict, FailureAttribution, FileAssertionDelta, FixturePair, LivenessReport,
    NonCargoComponent, StructuralRuleEngine, SupplyChainError, TrustRoot, TrustRootSigner,
    VerificationFinding, VerifierBackend, VerifyError, VerifyReport, VerifyRequest,
};
