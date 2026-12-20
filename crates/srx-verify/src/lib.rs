#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust risk-tiered verification lanes and soundness controls (`srx-verify`).

pub mod engine;
pub mod gates;
pub mod lattice;
pub mod types;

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
