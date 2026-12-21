use srx_proto::{
    AssuranceRank, Bucket, ChangeId, Disposition, Oid, RepoHashAlgo, Sha384Digest, UnknownReason,
    Verdict, VerificationStatus, VerifyLane,
};
use srx_verify::{
    FailureAttribution, ReplayTokenRunSample, SmtOutcome, SmtPolicyProofSample, SmtSolverKind,
    SqliteVerifyCache, VerifyError, VerusOutcome, VerusProofSample, evaluate_replay_token_run,
    evaluate_smt_policy_proof, evaluate_verus_proof, is_valid_tpbt_token,
};

fn sample_oid(seed: u8) -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [seed; 32],
    }
}

#[test]
fn v_test_09_replay_token_validation_and_reproducibility() {
    assert!(is_valid_tpbt_token("tpbt1_seed-001_ab"));
    assert!(is_valid_tpbt_token("tpbt2_XYZ_99"));
    assert!(!is_valid_tpbt_token("tpbt1_"));
    assert!(!is_valid_tpbt_token("tpbt3_abc"));
    assert!(!is_valid_tpbt_token("tpbt1_bad space"));

    let base = ReplayTokenRunSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: sample_oid(1),
        tree_sha384: Sha384Digest([2u8; 48]),
        eval_utc: "2026-12-21T10:00:00Z".to_owned(),
        duration_ms: 25,
        harness_id: "turmoil-sse".to_owned(),
        seed_hex: "00ff".to_owned(),
        failure_detected: false,
        replay_token: None,
        replay_reproduced_identically: false,
        fault_summary: String::new(),
        recorded_ns: 1,
    };
    let clean = evaluate_replay_token_run(&base).unwrap_or_else(|e| panic!("clean: {e}"));
    assert_eq!(clean.envelope.bucket, Bucket::Deterministic);
    assert_eq!(clean.lane, VerifyLane::Lane1);
    assert_eq!(clean.disposition, Disposition::ShipEligible);

    let mut repro = base.clone();
    repro.failure_detected = true;
    repro.replay_token = Some("tpbt2_drop-chunk-7".to_owned());
    repro.replay_reproduced_identically = true;
    repro.fault_summary = "reordered SSE delta".to_owned();
    let r = evaluate_replay_token_run(&repro).unwrap_or_else(|e| panic!("repro: {e}"));
    assert_eq!(r.envelope.status, VerificationStatus::CounterexampleFound);
    assert_eq!(r.envelope.verdict, Verdict::Fail);
    assert_eq!(r.disposition, Disposition::Block);
    assert_eq!(r.attribution, FailureAttribution::CodeDefect);
    assert_eq!(r.replay_tokens, vec!["tpbt2_drop-chunk-7".to_owned()]);
    assert_eq!(
        r.findings[0].replay_token.as_deref(),
        Some("tpbt2_drop-chunk-7")
    );

    let mut bad_tok = repro.clone();
    bad_tok.replay_token = Some("invalid".to_owned());
    let b = evaluate_replay_token_run(&bad_tok).unwrap_or_else(|e| panic!("bad tok: {e}"));
    assert_eq!(
        b.envelope.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::InternalError,
        }
    );
    assert_eq!(b.disposition, Disposition::Block);

    let mut non_repro = repro;
    non_repro.replay_reproduced_identically = false;
    let nr = evaluate_replay_token_run(&non_repro).unwrap_or_else(|e| panic!("non repro: {e}"));
    assert_eq!(nr.disposition, Disposition::Block);
    assert_eq!(nr.findings[0].rule_id, "PBT-REPLAY-TOKEN-INVALID");
}

#[test]
fn v_test_11_smt_policy_proof_rlimit_and_cedar_fail_closed() {
    let base = SmtPolicyProofSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T10:01:00Z".to_owned(),
        duration_ms: 80,
        solver: SmtSolverKind::Cvc5,
        solver_version: "1.3.1".to_owned(),
        rlimit: 100_000,
        policy_id: "srx-core-deny".to_owned(),
        policy_critical_cedar: true,
        outcome: SmtOutcome::UnsatProven,
        recorded_ns: 2,
    };
    let ok = evaluate_smt_policy_proof(&base).unwrap_or_else(|e| panic!("ok: {e}"));
    assert_eq!(ok.lane, VerifyLane::Lane1);
    assert_eq!(ok.assurance_rank, AssuranceRank::DeterministicProof);
    assert_eq!(ok.disposition, Disposition::ShipEligible);

    let mut sat = base.clone();
    sat.outcome = SmtOutcome::SatCounterexample {
        witness: "allow egress".to_owned(),
    };
    let s = evaluate_smt_policy_proof(&sat).unwrap_or_else(|e| panic!("sat: {e}"));
    assert_eq!(s.envelope.status, VerificationStatus::CounterexampleFound);
    assert_eq!(s.disposition, Disposition::Block);

    let mut rlimit_crit = base.clone();
    rlimit_crit.solver = SmtSolverKind::Z3OutOfProcess;
    rlimit_crit.outcome = SmtOutcome::RlimitExceeded;
    let rc = evaluate_smt_policy_proof(&rlimit_crit).unwrap_or_else(|e| panic!("rc: {e}"));
    assert_eq!(
        rc.envelope.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::SolverInconclusive,
        }
    );
    assert_eq!(rc.disposition, Disposition::Block);

    let mut rlimit_noncrit = rlimit_crit;
    rlimit_noncrit.policy_critical_cedar = false;
    assert_eq!(
        evaluate_smt_policy_proof(&rlimit_noncrit)
            .unwrap_or_else(|e| panic!("rnc: {e}"))
            .disposition,
        Disposition::Hold
    );

    let mut timed = base.clone();
    timed.outcome = SmtOutcome::TimedOut;
    let t = evaluate_smt_policy_proof(&timed).unwrap_or_else(|e| panic!("timed: {e}"));
    assert_eq!(t.envelope.status, VerificationStatus::TimedOut);
    assert_eq!(t.disposition, Disposition::Block);

    let mut err = base.clone();
    err.outcome = SmtOutcome::SolverError {
        detail: "crash".to_owned(),
    };
    let e = evaluate_smt_policy_proof(&err).unwrap_or_else(|e| panic!("err: {e}"));
    assert!(matches!(
        e.envelope.status,
        VerificationStatus::Error { .. }
    ));
    assert_eq!(e.disposition, Disposition::Block);

    let mut zero_rlimit = base;
    zero_rlimit.rlimit = 0;
    assert!(matches!(
        evaluate_smt_policy_proof(&zero_rlimit),
        Err(VerifyError::InvalidInput(_))
    ));
}

#[test]
fn v_test_13_verus_proof_never_maps_inconclusive_to_verified() {
    let base = VerusProofSample {
        change_id: ChangeId([3u8; 16]),
        tree_oid: sample_oid(3),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T10:02:00Z".to_owned(),
        duration_ms: 500,
        verus_version: "0.2026.12".to_owned(),
        rlimit: 10,
        verified_items: 12,
        failed_items: 0,
        target_path: "crates/srx-policy/src/lib.rs".to_owned(),
        outcome: VerusOutcome::Verified,
        recorded_ns: 3,
    };
    let ok = evaluate_verus_proof(&base).unwrap_or_else(|e| panic!("ok: {e}"));
    assert_eq!(ok.lane, VerifyLane::Lane2);
    assert_eq!(ok.disposition, Disposition::ShipEligible);

    let mut zero_items = base.clone();
    zero_items.verified_items = 0;
    let zi = evaluate_verus_proof(&zero_items).unwrap_or_else(|e| panic!("zi: {e}"));
    assert_eq!(zi.disposition, Disposition::Hold);
    assert_ne!(zi.envelope.status, VerificationStatus::Verified);

    let mut rlimit = base.clone();
    rlimit.outcome = VerusOutcome::RlimitExceeded;
    let rl = evaluate_verus_proof(&rlimit).unwrap_or_else(|e| panic!("rl: {e}"));
    assert_eq!(
        rl.envelope.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::SolverInconclusive,
        }
    );
    assert_eq!(rl.disposition, Disposition::Hold);

    let mut timed = base.clone();
    timed.outcome = VerusOutcome::TimedOut;
    let td = evaluate_verus_proof(&timed).unwrap_or_else(|e| panic!("td: {e}"));
    assert_eq!(td.envelope.status, VerificationStatus::TimedOut);
    assert_eq!(td.disposition, Disposition::Hold);

    let mut cex = base.clone();
    cex.outcome = VerusOutcome::CounterexampleFound {
        detail: "overflow".to_owned(),
    };
    let cx = evaluate_verus_proof(&cex).unwrap_or_else(|e| panic!("cx: {e}"));
    assert_eq!(cx.disposition, Disposition::Block);
    assert_eq!(cx.envelope.status, VerificationStatus::CounterexampleFound);

    let mut err = base;
    err.outcome = VerusOutcome::Error {
        detail: "bad flags".to_owned(),
    };
    let cache = SqliteVerifyCache::open_in_memory().unwrap_or_else(|e| panic!("cache: {e}"));
    assert!(cache.insert(&ok, 1).unwrap_or(false));
    assert!(!cache.insert(&td, 2).unwrap_or(true));
    assert!(
        !cache
            .insert(
                &evaluate_verus_proof(&err).unwrap_or_else(|e| panic!("err: {e}")),
                3
            )
            .unwrap_or(true)
    );
    assert_eq!(cache.count().unwrap_or(0), 1);
}

#[test]
fn formal_evaluators_reject_control_chars_and_unsafe_verus_paths() {
    let mut bad_pbt = ReplayTokenRunSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: sample_oid(1),
        tree_sha384: Sha384Digest([2u8; 48]),
        eval_utc: "2026-12-21T10:00:00Z".to_owned(),
        duration_ms: 10,
        harness_id: "bad\nharness".to_owned(),
        seed_hex: "00".to_owned(),
        failure_detected: false,
        replay_token: None,
        replay_reproduced_identically: false,
        fault_summary: String::new(),
        recorded_ns: 1,
    };
    assert!(matches!(
        evaluate_replay_token_run(&bad_pbt),
        Err(VerifyError::InvalidInput(_))
    ));
    bad_pbt.harness_id = "h".repeat(257);
    assert!(matches!(
        evaluate_replay_token_run(&bad_pbt),
        Err(VerifyError::InvalidInput(_))
    ));

    let mut bad_smt = SmtPolicyProofSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T10:01:00Z".to_owned(),
        duration_ms: 10,
        solver: SmtSolverKind::Cvc5,
        solver_version: "1.3.1\x1b".to_owned(),
        rlimit: 100,
        policy_id: "pol-1".to_owned(),
        policy_critical_cedar: true,
        outcome: SmtOutcome::UnsatProven,
        recorded_ns: 2,
    };
    assert!(matches!(
        evaluate_smt_policy_proof(&bad_smt),
        Err(VerifyError::InvalidInput(_))
    ));
    bad_smt.solver_version = "1.3.1".to_owned();
    bad_smt.policy_id = "p".repeat(257);
    assert!(matches!(
        evaluate_smt_policy_proof(&bad_smt),
        Err(VerifyError::InvalidInput(_))
    ));

    let base_verus = VerusProofSample {
        change_id: ChangeId([3u8; 16]),
        tree_oid: sample_oid(3),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T10:02:00Z".to_owned(),
        duration_ms: 10,
        verus_version: "0.2026.12".to_owned(),
        rlimit: 10,
        verified_items: 1,
        failed_items: 0,
        target_path: "crates/srx-policy/src/lib.rs".to_owned(),
        outcome: VerusOutcome::Verified,
        recorded_ns: 3,
    };
    for bad_path in [
        "../secret.rs",
        "/etc/passwd",
        "C:secret.rs",
        "bad\x07path.rs",
    ] {
        let mut s = base_verus.clone();
        s.target_path = bad_path.to_owned();
        assert!(
            matches!(evaluate_verus_proof(&s), Err(VerifyError::InvalidInput(_))),
            "expected InvalidInput for {bad_path:?}"
        );
    }
}
