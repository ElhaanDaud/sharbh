//! Unit and integration tests for `srx-dream` (`FF-040`, `V-INV-08`).

use srx_dream::{
    CandidateProposal, CandidateProposer, DeterministicVerifier, DreamBudget, DreamError,
    DreamLedger, DreamRunConfig, DreamWorker, RoundContext, StopReason, compute_prompt_digest,
    sanitize_proposal_for_admission,
};
use srx_oracle::{
    AuthorView, EvalUtc, HoldoutProbe, LocalOracleBarrier, OracleError, OracleStore, ProbeLiveness,
    ProbeRunOutcome, walk_tree_custody,
};
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EgressTier, EvidenceTier, Oid,
    ProtoVersion, RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus,
    VerifyLane,
};
use srx_verify::{CacheKey, FailureAttribution, VerifyReport};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use uuid::Uuid;

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-dream-test-{label}-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn make_report(tree: Sha384Digest, bucket: Bucket, status: VerificationStatus) -> VerifyReport {
    let verdict = status.to_verdict();
    let tier = if bucket == Bucket::Deterministic {
        EvidenceTier::DynamicTest
    } else {
        EvidenceTier::Heuristic
    };
    let rank = if bucket == Bucket::Deterministic {
        AssuranceRank::ScopedExecutedClean
    } else {
        AssuranceRank::UnverifiedCandidate
    };
    let disposition = if bucket == Bucket::Deterministic && verdict == Verdict::Pass {
        Disposition::Ship
    } else if bucket == Bucket::Deterministic {
        Disposition::Block
    } else {
        Disposition::Hold
    };
    let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32])
        .unwrap_or_else(|| panic!("invalid tree_oid"));
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *Uuid::now_v7().as_bytes(),
            change_id: ChangeId([1u8; 16]),
            tree_oid,
            pre_tree_sha384: tree,
            post_tree_sha384: tree,
            bucket,
            tier,
            status,
            verdict,
            verifier_id: "test-verifier".to_owned(),
            tool_version: "0.0.1".to_owned(),
            eval_utc: "2026-12-21T12:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([3u8; 32]),
            read_only_verified: true,
            summary: "test".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: rank,
        disposition,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: tree,
            tool_id: "test-verifier".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [4u8; 32],
            lane_config_sha256: [5u8; 32],
        },
        recorded_ns: 1_766_318_400_000_000_000,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

struct SeqProposer {
    items: Vec<CandidateProposal>,
    idx: usize,
}

impl CandidateProposer for SeqProposer {
    fn propose(&mut self, _ctx: &RoundContext) -> Result<Option<CandidateProposal>, DreamError> {
        let item = self.items.get(self.idx).cloned();
        if item.is_some() {
            self.idx += 1;
        }
        Ok(item)
    }
}

struct StaticVerifier {
    bucket: Bucket,
    status: VerificationStatus,
}

impl DeterministicVerifier for StaticVerifier {
    fn verify(&mut self, proposal: &CandidateProposal) -> Result<Vec<VerifyReport>, DreamError> {
        Ok(vec![make_report(
            proposal.tree_sha384,
            self.bucket,
            self.status.clone(),
        )])
    }
}

#[derive(Clone, Copy)]
enum ProbeMode {
    Pass,
    Inert,
    MutateTree,
}

struct ConfigurableProbe {
    mode: ProbeMode,
}

impl HoldoutProbe for ConfigurableProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        Ok(ProbeLiveness {
            detector_id: "cfg-probe".to_owned(),
            detector_version: "0.0.1".to_owned(),
            clean_control_ok: !matches!(self.mode, ProbeMode::Inert),
            planted_positive_ok: true,
        })
    }

    fn run_probe(
        &self,
        target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        if matches!(self.mode, ProbeMode::MutateTree) {
            let _ = fs::write(target_root.join("mutated.txt"), "oops");
        }
        let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32]).ok_or_else(|| {
            OracleError::IsolationCheckFailed {
                reason: "invalid tree_oid".to_owned(),
            }
        })?;
        Ok(ProbeRunOutcome {
            bucket: Bucket::Deterministic,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId([1u8; 16]),
                tree_oid,
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::DynamicTest,
                status: VerificationStatus::Verified,
                verdict: Verdict::Pass,
                verifier_id: "cfg-probe".to_owned(),
                tool_version: "0.0.1".to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms: 1,
                evidence_digest: ContentDigest([6u8; 32]),
                read_only_verified: true,
                summary: "ok".to_owned(),
            },
        })
    }
}

fn setup_oracle(
    dir: &Path,
    max_probes: u32,
    mode: ProbeMode,
) -> (
    PathBuf,
    Sha384Digest,
    Arc<OracleStore>,
    LocalOracleBarrier<ConfigurableProbe>,
) {
    let ws = dir.join("ws");
    fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    fs::write(ws.join("lib.rs"), "pub fn answer() -> u32 { 42 }\n")
        .unwrap_or_else(|e| panic!("write lib.rs: {e}"));
    let (tree_sha, _) = walk_tree_custody(&ws).unwrap_or_else(|e| panic!("custody: {e}"));
    let now_ns = 1_766_318_400_000_000_000i64;
    let store = Arc::new(
        OracleStore::open(&dir.join("srx-oracle.db"), now_ns)
            .unwrap_or_else(|e| panic!("open oracle: {e}")),
    );
    store
        .register_budget("suite-a", [1u8; 16], [2u8; 32], max_probes, now_ns)
        .unwrap_or_else(|e| panic!("register budget: {e}"));
    let barrier =
        LocalOracleBarrier::new(ws.clone(), Arc::clone(&store), ConfigurableProbe { mode });
    (ws, tree_sha, store, barrier)
}

fn base_proposal(
    id: &str,
    tree: Sha384Digest,
    score: u32,
    tokens: u64,
    wall_ms: u64,
) -> CandidateProposal {
    CandidateProposal {
        candidate_id: id.to_owned(),
        round: 1,
        tree_sha384: tree,
        diff_summary: "clean patch".to_owned(),
        prompt_sha256: compute_prompt_digest("secret raw prompt text"),
        tokens_consumed: tokens,
        wall_ms,
        score_milli: score,
        metadata: BTreeMap::new(),
    }
}

fn base_config(budget: DreamBudget) -> DreamRunConfig {
    DreamRunConfig {
        run_id: [0xAA; 16],
        task_id: "task-dream".to_owned(),
        suite_id: "suite-a".to_owned(),
        eval_utc: EvalUtc("2026-12-21T12:00:00Z".to_owned()),
        budget,
    }
}

#[test]
fn budget_rejects_non_airgap_and_invalid_caps() {
    for bad_egress in [EgressTier::LanVpnMesh, EgressTier::InternetRelay] {
        let b = DreamBudget {
            egress_tier: bad_egress,
            ..DreamBudget::default()
        };
        assert!(matches!(
            b.validate(),
            Err(DreamError::EgressNotAirgapLocal(_))
        ));
    }
    let zero_rounds = DreamBudget {
        max_rounds: 0,
        ..DreamBudget::default()
    };
    assert!(zero_rounds.validate().is_err());

    let huge_tokens = DreamBudget {
        max_total_tokens: 9_999_999,
        ..DreamBudget::default()
    };
    assert!(huge_tokens.validate().is_err());
}

#[test]
fn redaction_guard_blocks_raw_prompt_keys_and_secrets() {
    let tree = Sha384Digest([0x11; 48]);
    let mut bad_key = base_proposal("c-1", tree, 500, 100, 10);
    bad_key
        .metadata
        .insert("raw_prompt".to_owned(), "do not persist".to_owned());
    assert!(sanitize_proposal_for_admission(&bad_key).is_err());

    let mut bad_secret = base_proposal("c-2", tree, 500, 100, 10);
    bad_secret.diff_summary = "added key ghp_1234567890abcdef1234".to_owned();
    assert!(sanitize_proposal_for_admission(&bad_secret).is_err());

    let clean = base_proposal("c-3", tree, 500, 100, 10);
    assert!(sanitize_proposal_for_admission(&clean).is_ok());
}

#[test]
fn non_deterministic_only_never_admits_and_budget_caps_halt() {
    let dir = temp_dir("nondet-caps");
    let (_ws, tree, store, barrier) = setup_oracle(&dir, 4, ProbeMode::Pass);

    let items = vec![
        base_proposal("c-1", tree, 200, 100, 10),
        base_proposal("c-2", tree, 200, 100, 10),
        base_proposal("c-3", tree, 200, 100, 10),
    ];
    let mut worker = DreamWorker::new(
        SeqProposer { items, idx: 0 },
        StaticVerifier {
            bucket: Bucket::NonDeterministic,
            status: VerificationStatus::Verified,
        },
        barrier,
        None,
    );
    let summary = worker
        .run(&base_config(DreamBudget {
            max_stall_rounds: 2,
            ..DreamBudget::default()
        }))
        .unwrap_or_else(|e| panic!("run failed: {e}"));
    assert_eq!(summary.stop_reason, StopReason::StallLimitReached);
    assert!(summary.admitted_candidate_id.is_none());
    assert_eq!(summary.oracle_probes_used, 0);
    let (consumed, _max) = store
        .budget_status("suite-a")
        .unwrap_or_else(|e| panic!("budget status: {e}"));
    assert_eq!(consumed, 0);

    // Token exhaustion stops before calling verifier/oracle.
    let (_ws2, tree2, _store2, barrier2) = setup_oracle(&dir.join("tok"), 2, ProbeMode::Pass);
    let mut tok_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("c-big", tree2, 500, 500, 10)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier2,
        None,
    );
    let tok_sum = tok_worker
        .run(&base_config(DreamBudget {
            max_total_tokens: 100,
            ..DreamBudget::default()
        }))
        .unwrap_or_else(|e| panic!("tok run: {e}"));
    assert_eq!(tok_sum.stop_reason, StopReason::TokenBudgetExhausted);

    // Wall-time exhaustion stops fail-closed.
    let (_ws3, tree3, _store3, barrier3) = setup_oracle(&dir.join("wall"), 2, ProbeMode::Pass);
    let mut wall_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("c-slow", tree3, 500, 10, 500)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier3,
        None,
    );
    let wall_sum = wall_worker
        .run(&base_config(DreamBudget {
            max_wall_ms: 100,
            ..DreamBudget::default()
        }))
        .unwrap_or_else(|e| panic!("wall run: {e}"));
    assert_eq!(wall_sum.stop_reason, StopReason::WallTimeBudgetExhausted);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_admit_inert_readonly_exhaustion_and_ledger_recovery() {
    let dir = temp_dir("e2e");

    // (a) Admitted pass with receipt mirror + ack and zero raw prompt leakage.
    let pass_dir = dir.join("pass");
    let (_ws, tree, store, barrier) = setup_oracle(&pass_dir, 2, ProbeMode::Pass);
    let ledger_path = pass_dir.join("dream.jsonl");
    let ledger = DreamLedger::open(&ledger_path).unwrap_or_else(|e| panic!("ledger: {e}"));
    let mut worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-ok", tree, 950, 200, 20)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier,
        Some(ledger),
    );
    let summary = worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("admit run: {e}"));
    assert_eq!(summary.stop_reason, StopReason::Admitted);
    assert_eq!(summary.admitted_candidate_id.as_deref(), Some("cand-ok"));
    assert!(summary.admitted_receipt_id.is_some());
    assert_eq!(summary.mirrored_receipts, 1);
    let pending = store
        .pending_receipts(10)
        .unwrap_or_else(|e| panic!("pending: {e}"));
    assert!(pending.is_empty(), "mirrored receipts must be acked");

    let text = fs::read_to_string(&ledger_path).unwrap_or_default();
    assert!(!text.contains("secret raw prompt text"));

    // Simulate a truncated trailing crash line and confirm recovery succeeds cleanly.
    let mut f = OpenOptions::new()
        .append(true)
        .open(&ledger_path)
        .unwrap_or_else(|e| panic!("append tail: {e}"));
    let _ = f.write_all(b"{\"round\":2,\"candidate_id\":\"trun");
    drop(f);
    let recovered = DreamLedger::open(&ledger_path)
        .unwrap_or_else(|e| panic!("reopen ledger: {e}"))
        .recover()
        .unwrap_or_else(|e| panic!("recover: {e}"));
    assert!(recovered.truncated_tail_discarded);
    assert_eq!(
        recovered.last_admitted_candidate.as_deref(),
        Some("cand-ok")
    );
    assert_eq!(recovered.mirrored_receipt_ids.len(), 1);

    // (b) DetectorInert fail-closed stop.
    let inert_dir = dir.join("inert");
    let (_ws_i, tree_i, _s_i, barrier_i) = setup_oracle(&inert_dir, 2, ProbeMode::Inert);
    let mut inert_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-i", tree_i, 900, 10, 5)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier_i,
        None,
    );
    let inert_sum = inert_worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("inert run: {e}"));
    assert_eq!(inert_sum.stop_reason, StopReason::DetectorInert);

    // (c) Tree mutation stops fail-closed as ReadOnlyViolation.
    let ro_dir = dir.join("ro");
    let (_ws_r, tree_r, _s_r, barrier_r) = setup_oracle(&ro_dir, 2, ProbeMode::MutateTree);
    let mut ro_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-r", tree_r, 900, 10, 5)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier_r,
        None,
    );
    let ro_sum = ro_worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("ro run: {e}"));
    assert_eq!(ro_sum.stop_reason, StopReason::ReadOnlyViolation);

    // (d) Oracle ProbeBudgetExhausted fail-closed stop.
    let ex_dir = dir.join("exhausted");
    let (_ws_e, tree_e, _s_e, barrier_e) = setup_oracle(&ex_dir, 0, ProbeMode::Pass);
    let mut ex_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-e", tree_e, 900, 10, 5)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier_e,
        None,
    );
    let ex_sum = ex_worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("ex run: {e}"));
    assert_eq!(ex_sum.stop_reason, StopReason::OracleBudgetExhausted);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_self_test_and_v_inv_08_manifest_isolation() {
    let output = Command::new(env!("CARGO_BIN_EXE_srx-dream"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-dream --self-test: {e}"));
    assert!(
        output.status.success(),
        "self-test failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("airgap=pass bucket_d=pass oracle=pass ledger=pass"));

    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let verify_toml = fs::read_to_string(crates.join("srx-verify/Cargo.toml"))
        .unwrap_or_else(|e| panic!("read srx-verify Cargo.toml: {e}"));
    assert!(!verify_toml.contains("srx-oracle"));
    assert!(!verify_toml.contains("srx-dream"));

    let oracle_toml = fs::read_to_string(crates.join("srx-oracle/Cargo.toml"))
        .unwrap_or_else(|e| panic!("read srx-oracle Cargo.toml: {e}"));
    assert!(!oracle_toml.contains("srx-verify"));
    assert!(!oracle_toml.contains("srx-dream"));

    let dream_toml = include_str!("../Cargo.toml");
    for banned in [
        "tokio",
        "rustls",
        "native-tls",
        "reqwest",
        "hyper",
        "iroh",
        "openssl-sys",
        "srxd",
    ] {
        assert!(
            !dream_toml.contains(banned),
            "srx-dream must not depend on {banned}"
        );
    }
}

#[test]
fn hardening_metadata_normalization_and_bounds() {
    let tree = Sha384Digest([0x22; 48]);
    for bad_key in ["api-key", "System-Prompt", "auth_header", "session-id"] {
        let mut prop = base_proposal("c-norm", tree, 500, 10, 5);
        prop.metadata.insert(bad_key.to_owned(), "val".to_owned());
        assert!(
            sanitize_proposal_for_admission(&prop).is_err(),
            "expected forbidden normalized key '{bad_key}' to be rejected"
        );
    }

    let mut long_key = base_proposal("c-klen", tree, 500, 10, 5);
    long_key.metadata.insert("k".repeat(65), "ok".to_owned());
    assert!(sanitize_proposal_for_admission(&long_key).is_err());

    let mut long_val = base_proposal("c-vlen", tree, 500, 10, 5);
    long_val
        .metadata
        .insert("note".to_owned(), "v".repeat(1_025));
    assert!(sanitize_proposal_for_admission(&long_val).is_err());

    let mut ctrl_val = base_proposal("c-ctrl", tree, 500, 10, 5);
    ctrl_val
        .metadata
        .insert("note".to_owned(), "bad\x1b[31mval".to_owned());
    assert!(sanitize_proposal_for_admission(&ctrl_val).is_err());
}

#[test]
fn hardening_ledger_traversal_symlink_and_post_crash_repair() {
    let dir = temp_dir("ledger-hardening");
    assert!(DreamLedger::open(dir.join("..").join("escape.jsonl")).is_err());

    #[cfg(unix)]
    {
        let target = dir.join("real.jsonl");
        fs::write(&target, "").unwrap_or_else(|e| panic!("write target: {e}"));
        let link = dir.join("link.jsonl");
        std::os::unix::fs::symlink(&target, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(DreamLedger::open(&link).is_err());
    }

    let ledger_path = dir.join("repair.jsonl");
    let ledger = DreamLedger::open(&ledger_path).unwrap_or_else(|e| panic!("open: {e}"));
    let rec1 = srx_dream::DreamJournalRecord {
        round: 1,
        candidate_id: "c1".to_owned(),
        tree_sha384: Sha384Digest([1u8; 48]),
        prompt_sha256: compute_prompt_digest("p1"),
        disposition: Disposition::Hold,
        oracle_receipt_id: None,
        oracle_verdict: None,
        stop_reason: None,
        eval_utc: "2026-12-21T12:00:00Z".to_owned(),
    };
    ledger
        .append(&rec1)
        .unwrap_or_else(|e| panic!("append 1: {e}"));

    let mut f = OpenOptions::new()
        .append(true)
        .open(&ledger_path)
        .unwrap_or_else(|e| panic!("append tail: {e}"));
    let _ = f.write_all(b"{\"round\":2,\"candidate_id\":\"trun");
    drop(f);

    let rec2 = srx_dream::DreamJournalRecord {
        round: 2,
        candidate_id: "c2".to_owned(),
        ..rec1
    };
    ledger
        .append(&rec2)
        .unwrap_or_else(|e| panic!("append 2: {e}"));

    let recovered = ledger.recover().unwrap_or_else(|e| panic!("recover: {e}"));
    assert!(!recovered.truncated_tail_discarded);
    assert_eq!(recovered.records.len(), 2);
    assert_eq!(recovered.records[1].candidate_id, "c2");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hardening_worker_custody_binding_and_foreign_receipt_mirror() {
    struct MismatchVerifier;
    impl DeterministicVerifier for MismatchVerifier {
        fn verify(
            &mut self,
            proposal: &CandidateProposal,
        ) -> Result<Vec<VerifyReport>, DreamError> {
            let mut rep = make_report(
                proposal.tree_sha384,
                Bucket::Deterministic,
                VerificationStatus::Verified,
            );
            rep.envelope.post_tree_sha384 = Sha384Digest([0x99; 48]);
            Ok(vec![rep])
        }
    }

    let dir = temp_dir("worker-hardening");
    let (_ws, tree, store, barrier) = setup_oracle(&dir, 4, ProbeMode::Pass);

    // Mismatched post_tree_sha384 from verifier must never invoke oracle or admit.
    let mut bad_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("c-mismatch", tree, 900, 10, 5)],
            idx: 0,
        },
        MismatchVerifier,
        barrier,
        None,
    );
    let bad_sum = bad_worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("bad run: {e}"));
    assert_eq!(bad_sum.stop_reason, StopReason::ProposerExhausted);
    assert_eq!(bad_sum.oracle_probes_used, 0);
    assert!(bad_sum.admitted_candidate_id.is_none());

    // Pre-existing pending oracle receipt must NOT be stamped Admitted or attributed to new candidate.
    let stale_dir = dir.join("stale");
    let (_ws_s, tree_s, store_s, barrier_s) = setup_oracle(&stale_dir, 4, ProbeMode::Pass);
    let stale_id = [0x55u8; 16];
    let stale_view = AuthorView {
        run_id: [0x11; 16],
        task_id: "old-task".to_owned(),
        candidate_bundle_sha256: compute_prompt_digest("old"),
        candidate_tree_sha384: tree_s,
        eval_utc: EvalUtc("2026-12-21T11:00:00Z".to_owned()),
        requested_suite_id: "suite-a".to_owned(),
    };
    let now_ns = 1_766_318_400_000_000_000i64;
    store_s
        .reserve_probe(stale_id, &stale_view, tree_s, Bucket::Deterministic, now_ns)
        .unwrap_or_else(|e| panic!("reserve stale: {e}"));
    let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32])
        .unwrap_or_else(|| panic!("invalid tree_oid"));
    let stale_env = VerificationEnvelope {
        schema_version: ProtoVersion::CURRENT,
        envelope_id: *Uuid::now_v7().as_bytes(),
        change_id: ChangeId([1u8; 16]),
        tree_oid,
        pre_tree_sha384: tree_s,
        post_tree_sha384: tree_s,
        bucket: Bucket::Deterministic,
        tier: EvidenceTier::DynamicTest,
        status: VerificationStatus::Verified,
        verdict: Verdict::Pass,
        verifier_id: "old-probe".to_owned(),
        tool_version: "0.0.1".to_owned(),
        eval_utc: "2026-12-21T11:00:00Z".to_owned(),
        duration_ms: 1,
        evidence_digest: ContentDigest([7u8; 32]),
        read_only_verified: true,
        summary: "stale".to_owned(),
    };
    store_s
        .complete_probe(stale_id, tree_s, true, &stale_env, now_ns)
        .unwrap_or_else(|e| panic!("complete stale: {e}"));

    let ledger_path = stale_dir.join("dream.jsonl");
    let ledger = DreamLedger::open(&ledger_path).unwrap_or_else(|e| panic!("open ledger: {e}"));
    let mut worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-new", tree_s, 950, 10, 5)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        barrier_s,
        Some(ledger),
    );
    let sum = worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("stale run: {e}"));
    assert_eq!(sum.stop_reason, StopReason::Admitted);
    let recovered = DreamLedger::open(&ledger_path)
        .unwrap_or_else(|e| panic!("reopen: {e}"))
        .recover()
        .unwrap_or_else(|e| panic!("recover: {e}"));
    let stale_rec = recovered
        .records
        .iter()
        .find(|r| r.oracle_receipt_id == Some(stale_id))
        .unwrap_or_else(|| panic!("missing mirrored stale receipt"));
    assert_eq!(stale_rec.stop_reason, None);
    assert_eq!(stale_rec.candidate_id, "recovered-pending-suite-a");
    assert_eq!(stale_rec.disposition, Disposition::Hold);

    // Non-admitted oracle receipt must be written once (no duplicate line for same receipt_id).
    struct FailProbe;
    impl HoldoutProbe for FailProbe {
        fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
            Ok(ProbeLiveness {
                detector_id: "fail-probe".to_owned(),
                detector_version: "0.0.1".to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            })
        }
        fn run_probe(
            &self,
            _target_root: &Path,
            view: &AuthorView,
        ) -> Result<ProbeRunOutcome, OracleError> {
            let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32]).ok_or_else(|| {
                OracleError::IsolationCheckFailed {
                    reason: "invalid tree_oid".to_owned(),
                }
            })?;
            Ok(ProbeRunOutcome {
                bucket: Bucket::Deterministic,
                envelope: VerificationEnvelope {
                    schema_version: ProtoVersion::CURRENT,
                    envelope_id: *Uuid::now_v7().as_bytes(),
                    change_id: ChangeId([1u8; 16]),
                    tree_oid,
                    pre_tree_sha384: view.candidate_tree_sha384,
                    post_tree_sha384: view.candidate_tree_sha384,
                    bucket: Bucket::Deterministic,
                    tier: EvidenceTier::DynamicTest,
                    status: VerificationStatus::Violated,
                    verdict: Verdict::Fail,
                    verifier_id: "fail-probe".to_owned(),
                    tool_version: "0.0.1".to_owned(),
                    eval_utc: view.eval_utc.0.clone(),
                    duration_ms: 1,
                    evidence_digest: ContentDigest([8u8; 32]),
                    read_only_verified: true,
                    summary: "failed".to_owned(),
                },
            })
        }
    }
    let fail_dir = dir.join("fail");
    let ws_f = fail_dir.join("ws");
    fs::create_dir_all(&ws_f).unwrap_or_else(|e| panic!("mkdir ws_f: {e}"));
    fs::write(ws_f.join("lib.rs"), "pub fn x() {}\n").unwrap_or_else(|e| panic!("write: {e}"));
    let (tree_f, _) = walk_tree_custody(&ws_f).unwrap_or_else(|e| panic!("custody: {e}"));
    let store_f = Arc::new(
        OracleStore::open(&fail_dir.join("srx-oracle.db"), now_ns)
            .unwrap_or_else(|e| panic!("open: {e}")),
    );
    store_f
        .register_budget("suite-a", [1u8; 16], [2u8; 32], 4, now_ns)
        .unwrap_or_else(|e| panic!("reg: {e}"));
    let fail_ledger_path = fail_dir.join("dream.jsonl");
    let fail_ledger =
        DreamLedger::open(&fail_ledger_path).unwrap_or_else(|e| panic!("open fail ledger: {e}"));
    let mut fail_worker = DreamWorker::new(
        SeqProposer {
            items: vec![base_proposal("cand-fail", tree_f, 500, 10, 5)],
            idx: 0,
        },
        StaticVerifier {
            bucket: Bucket::Deterministic,
            status: VerificationStatus::Verified,
        },
        LocalOracleBarrier::new(ws_f, Arc::clone(&store_f), FailProbe),
        Some(fail_ledger),
    );
    let fail_sum = fail_worker
        .run(&base_config(DreamBudget::default()))
        .unwrap_or_else(|e| panic!("fail run: {e}"));
    assert_eq!(fail_sum.stop_reason, StopReason::ProposerExhausted);
    let fail_rec = DreamLedger::open(&fail_ledger_path)
        .unwrap_or_else(|e| panic!("reopen fail: {e}"))
        .recover()
        .unwrap_or_else(|e| panic!("recover fail: {e}"));
    assert_eq!(fail_rec.records.len(), 1);
    let _ = store;
    let _ = fs::remove_dir_all(&dir);
}
