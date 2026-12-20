use srx_lint::SteGlossary;
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, UnknownReason, Verdict, VerificationEnvelope, VerificationStatus,
    VerifyLane,
};
use srx_verify::{
    AssertionBalanceGate, CacheKey, DiffScopeCeiling, FailureAttribution, FileAssertionDelta,
    LivenessReport, RulePromotionTracker, SteLintBackend, SupplyChainError, TrustRoot,
    TrustRootSigner, VerifierBackend, VerifyCache, VerifyError, VerifyReport, VerifyRequest,
    VerifyScheduler, compute_disposition, evaluate_assertion_balance, evaluate_diff_scope,
    verify_override_allowed, verify_trust_root,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};
use uuid::Uuid;

fn sample_request(root: &str, paths: Vec<String>) -> VerifyRequest {
    VerifyRequest {
        change_id: ChangeId([1u8; 16]),
        tree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [2u8; 32],
        },
        lane: VerifyLane::Lane0,
        worktree_root: root.to_owned(),
        changed_paths: paths,
        eval_utc: "2026-12-20T12:00:00Z".to_owned(),
        timeout_ms: 5_000,
        rlimit: None,
    }
}

fn make_report(
    bucket: Bucket,
    tier: EvidenceTier,
    rank: AssuranceRank,
    status: VerificationStatus,
    disposition: Disposition,
    read_only_verified: bool,
) -> VerifyReport {
    let verdict = status.to_verdict();
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *Uuid::now_v7().as_bytes(),
            change_id: ChangeId([1u8; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [2u8; 32],
            },
            pre_tree_sha384: Sha384Digest([0u8; 48]),
            post_tree_sha384: Sha384Digest([0u8; 48]),
            bucket,
            tier,
            status,
            verdict,
            verifier_id: "test".to_owned(),
            tool_version: "0.1.0".to_owned(),
            eval_utc: "2026-12-20T12:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([0u8; 32]),
            read_only_verified,
            summary: "test".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: rank,
        disposition,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: Sha384Digest([0u8; 48]),
            tool_id: "test".to_owned(),
            tool_version: "0.1.0".to_owned(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        },
        recorded_ns: 0,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

struct MockBackend {
    id: &'static str,
    bucket: Bucket,
    clean_ok: bool,
    planted_ok: bool,
    status: VerificationStatus,
    disposition: Disposition,
    mutate_file: Option<std::path::PathBuf>,
    calls: AtomicU32,
}

impl VerifierBackend for MockBackend {
    fn tool_id(&self) -> &str {
        self.id
    }

    fn tool_version(&self) -> &str {
        "1.0.0"
    }

    fn lane(&self) -> VerifyLane {
        VerifyLane::Lane0
    }

    fn bucket(&self) -> Bucket {
        self.bucket
    }

    fn run_liveness(&self) -> Result<LivenessReport, VerifyError> {
        Ok(LivenessReport {
            detector_id: self.id.to_owned(),
            clean_twin_passed: self.clean_ok,
            planted_positive_caught: self.planted_ok,
            matched_rule_id: self.planted_ok.then(|| "MOCK-001".to_owned()),
            inert_code: (!(self.clean_ok && self.planted_ok))
                .then(|| "STANDALONE_INSTRUMENT_INERT".to_owned()),
        })
    }

    fn execute(&self, _req: &VerifyRequest) -> Result<VerifyReport, VerifyError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(path) = &self.mutate_file {
            std::fs::write(path, b"tampered").map_err(|e| VerifyError::Io(e.to_string()))?;
        }
        Ok(make_report(
            self.bucket,
            EvidenceTier::BoundedProof,
            AssuranceRank::DeterministicProof,
            self.status.clone(),
            self.disposition,
            true,
        ))
    }
}

#[test]
fn epistemic_subordination_and_override_rules() {
    let det_fail = make_report(
        Bucket::Deterministic,
        EvidenceTier::BoundedProof,
        AssuranceRank::DeterministicProof,
        VerificationStatus::Violated,
        Disposition::Block,
        true,
    );
    let llm_pass = make_report(
        Bucket::NonDeterministic,
        EvidenceTier::FormalProof, // Attempts escalation; must be capped!
        AssuranceRank::ScopedExecutedClean,
        VerificationStatus::Verified,
        Disposition::Ship,
        true,
    );

    // Bucket N cannot clear Bucket D failure.
    assert_eq!(
        compute_disposition(&[det_fail.clone(), llm_pass.clone()]),
        Disposition::Block
    );
    assert!(!verify_override_allowed(
        &det_fail.envelope,
        &llm_pass.envelope
    ));

    // Bucket N alone never exceeds Hold.
    assert_eq!(compute_disposition(&[llm_pass]), Disposition::Hold);

    // ExperimentalPrototype is quarantined and does not block deterministic pass.
    let det_pass = make_report(
        Bucket::Deterministic,
        EvidenceTier::BoundedProof,
        AssuranceRank::ScopedExecutedClean,
        VerificationStatus::Verified,
        Disposition::ShipEligible,
        true,
    );
    let proto_block = make_report(
        Bucket::Deterministic,
        EvidenceTier::Heuristic,
        AssuranceRank::ExperimentalPrototype,
        VerificationStatus::Violated,
        Disposition::Block,
        true,
    );
    assert_eq!(
        compute_disposition(&[det_pass, proto_block]),
        Disposition::ShipEligible
    );
    assert_eq!(compute_disposition(&[]), Disposition::Hold);
}

#[test]
fn liveness_self_test_cache_policy_mutation_and_ste_backend() {
    let dir = std::env::temp_dir().join(format!("srx-verify-test-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let doc = dir.join("guide.md");
    std::fs::write(&doc, "Run cargo test.\n").unwrap_or_else(|e| panic!("write clean: {e}"));

    let mut sched = VerifyScheduler::new();
    let req = sample_request(&dir.display().to_string(), vec!["guide.md".to_owned()]);

    // Live SteLintBackend passes clean ASD-STE100 text and caches result.
    let ste = SteLintBackend::new(SteGlossary::default());
    let r1 = sched
        .run_backend(&ste, &req, [1u8; 32], [2u8; 32], 100)
        .unwrap_or_else(|e| panic!("ste clean: {e}"));
    assert_eq!(r1.disposition, Disposition::ShipEligible);
    assert_eq!(sched.cache.len(), 1);

    // Non-UTC eval_utc rejected fail-closed.
    let mut bad_req = req.clone();
    bad_req.eval_utc = "2026-12-20 12:00:00".to_owned();
    assert!(
        sched
            .run_backend(&ste, &bad_req, [1u8; 32], [2u8; 32], 101)
            .is_err()
    );

    // Planted STE violation blocks.
    std::fs::write(&doc, "We should utilize this tool.\n")
        .unwrap_or_else(|e| panic!("write dirty: {e}"));
    let r_dirty = sched
        .run_backend(&ste, &req, [1u8; 32], [2u8; 32], 102)
        .unwrap_or_else(|e| panic!("ste dirty: {e}"));
    assert!(!r_dirty.findings.is_empty());

    // Inert detector returns DetectorInert + Block + STANDALONE_INSTRUMENT_INERT and skips cache.
    let inert = MockBackend {
        id: "inert-mock",
        bucket: Bucket::Deterministic,
        clean_ok: true,
        planted_ok: false,
        status: VerificationStatus::Verified,
        disposition: Disposition::Ship,
        mutate_file: None,
        calls: AtomicU32::new(0),
    };
    let r_inert = sched
        .run_backend(&inert, &req, [3u8; 32], [4u8; 32], 103)
        .unwrap_or_else(|e| panic!("inert: {e}"));
    assert_eq!(
        r_inert.envelope.verdict,
        Verdict::Unknown {
            reason: UnknownReason::DetectorInert
        }
    );
    assert_eq!(r_inert.disposition, Disposition::Block);
    assert_eq!(
        r_inert.metadata.get("inert_code").map(String::as_str),
        Some("STANDALONE_INSTRUMENT_INERT")
    );
    assert_eq!(inert.calls.load(Ordering::SeqCst), 0);

    // Transient TimedOut is never cached.
    let mut cache = VerifyCache::new();
    let timeout_rep = make_report(
        Bucket::Deterministic,
        EvidenceTier::DynamicTest,
        AssuranceRank::CoverageGap,
        VerificationStatus::TimedOut,
        Disposition::Hold,
        true,
    );
    assert!(!cache.insert(timeout_rep));
    assert!(cache.is_empty());

    // Target mutation during verification forces TreeMutated + Block.
    let mutator = MockBackend {
        id: "mutator",
        bucket: Bucket::Deterministic,
        clean_ok: true,
        planted_ok: true,
        status: VerificationStatus::Verified,
        disposition: Disposition::ShipEligible,
        mutate_file: Some(doc),
        calls: AtomicU32::new(0),
    };
    let r_mut = sched
        .run_backend(&mutator, &req, [5u8; 32], [6u8; 32], 104)
        .unwrap_or_else(|e| panic!("mutator: {e}"));
    assert!(!r_mut.envelope.read_only_verified);
    assert_eq!(
        r_mut.envelope.verdict,
        Verdict::Unknown {
            reason: UnknownReason::TreeMutated
        }
    );
    assert_eq!(r_mut.disposition, Disposition::Block);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn diff_scope_assertion_balance_promotion_and_trust_root() {
    let ceiling = DiffScopeCeiling {
        max_files: 3,
        max_changed_lines: 50,
        forbidden_globs: vec!["**/*.env".to_owned(), "secrets/*.pem".to_owned()],
        protected_paths: vec![".git/config".to_owned()],
    };
    assert_eq!(
        evaluate_diff_scope(&ceiling, &["src/lib.rs".to_owned()], 20, 10).disposition,
        Disposition::ShipEligible
    );
    let bad = evaluate_diff_scope(
        &ceiling,
        &[
            "a/.env".to_owned(),
            ".git/config".to_owned(),
            "c.rs".to_owned(),
            "d.rs".to_owned(),
        ],
        80,
        10,
    );
    assert_eq!(bad.disposition, Disposition::Block);
    assert_eq!(bad.matched_forbidden.len(), 1);
    assert_eq!(bad.matched_protected.len(), 1);

    // Assertion balance gate flags tautology and count regression.
    let gate = AssertionBalanceGate {
        rule_pack_sha256: [0u8; 32],
        blocked_patterns: vec!["assert!(true)".to_owned()],
        enforce_per_file_floor: true,
    };
    let (_, disp, findings) = evaluate_assertion_balance(
        &gate,
        &[FileAssertionDelta {
            rel_path: "tests/foo.rs".to_owned(),
            before_assertions: 5,
            after_assertions: 3,
            blocked_hits: vec!["assert!(true)".to_owned()],
        }],
    );
    assert_eq!(disp, Disposition::Block);
    assert_eq!(findings.len(), 2);

    // RulePromotionTracker emits FixturePair scaffold exactly at threshold 3.
    let mut tracker = RulePromotionTracker::default();
    assert!(tracker.record_rejection("sig-a", "E001").is_none());
    assert!(tracker.record_rejection("sig-a", "E001").is_none());
    let pair = tracker
        .record_rejection("sig-a", "E001")
        .unwrap_or_else(|| panic!("expected promotion scaffold at count 3"));
    assert_eq!(pair.expected_code, "E001");
    assert_eq!(tracker.count("sig-a"), 3);

    // TrustRoot anti-rollback, expiry, revocation, and SoD quorum.
    let mut revoked = BTreeSet::new();
    revoked.insert("k3".to_owned());
    let root = TrustRoot {
        version: 2,
        not_before_ns: 100,
        expires_ns: 500,
        quorum_m: 2,
        signers: vec![
            TrustRootSigner {
                key_id: "k1".to_owned(),
                principal_nfc: "alice".to_owned(),
                public_key_bytes: vec![1; 32],
            },
            TrustRootSigner {
                key_id: "k2".to_owned(),
                principal_nfc: "bob".to_owned(),
                public_key_bytes: vec![2; 32],
            },
            TrustRootSigner {
                key_id: "k3".to_owned(),
                principal_nfc: "carol".to_owned(),
                public_key_bytes: vec![3; 32],
            },
        ],
        revoked_key_ids: revoked,
    };
    assert!(verify_trust_root(&root, 2, 200, &["k1".to_owned(), "k2".to_owned()]).is_ok());
    assert!(matches!(
        verify_trust_root(&root, 3, 200, &["k1".to_owned(), "k2".to_owned()]),
        Err(SupplyChainError::RollbackDetected { .. })
    ));
    assert!(matches!(
        verify_trust_root(&root, 2, 999, &["k1".to_owned(), "k2".to_owned()]),
        Err(SupplyChainError::ExpiredTrustRoot(_))
    ));
    assert!(matches!(
        verify_trust_root(&root, 2, 200, &["k1".to_owned(), "k3".to_owned()]),
        Err(SupplyChainError::RevokedSigner(_))
    ));
    assert!(matches!(
        verify_trust_root(&root, 2, 200, &["k1".to_owned(), "k1".to_owned()]),
        Err(SupplyChainError::SodViolation(_))
    ));
}

#[test]
fn srx_verify_cli_self_test_exits_zero() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("run srx-verify --self-test: {e}"));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("srx-verify self-test OK"));
}
