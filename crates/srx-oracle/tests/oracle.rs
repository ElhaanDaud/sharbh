use srx_oracle::{
    AuthorView, EvalUtc, HoldoutProbe, LocalOracleBarrier, MAX_AUTHOR_VIEW_BYTES,
    MAX_CUSTODY_DEPTH, OracleBarrier, OracleError, OracleStore, ProbeLiveness, ProbeRunOutcome,
    decode_author_view_json, walk_tree_custody,
};
use srx_proto::{
    Bucket, ChangeId, ContentDigest, EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha256Digest,
    Sha384Digest, UnknownReason, Verdict, VerificationEnvelope, VerificationStatus,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

struct MockProbe {
    clean_ok: bool,
    planted_ok: bool,
    mutate_file: Option<PathBuf>,
}

impl HoldoutProbe for MockProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        Ok(ProbeLiveness {
            detector_id: "holdout-mock".to_owned(),
            detector_version: "1.0.0".to_owned(),
            clean_control_ok: self.clean_ok,
            planted_positive_ok: self.planted_ok,
        })
    }

    fn run_probe(
        &self,
        _target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        if let Some(p) = &self.mutate_file {
            std::fs::write(p, b"mutated").map_err(|e| OracleError::IsolationCheckFailed {
                reason: e.to_string(),
            })?;
        }
        Ok(ProbeRunOutcome {
            bucket: Bucket::Deterministic,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId([0u8; 16]),
                tree_oid: Oid {
                    algo: RepoHashAlgo::Sha256,
                    bytes: [0u8; 32],
                },
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::DynamicTest,
                status: VerificationStatus::Verified,
                verdict: Verdict::Pass,
                verifier_id: "srx-oracle".to_owned(),
                tool_version: "0.1.0".to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms: 5,
                evidence_digest: ContentDigest([0u8; 32]),
                read_only_verified: true,
                summary: "holdout passed".to_owned(),
            },
        })
    }
}

fn make_author_view(tree_sha: Sha384Digest, suite_id: &str) -> AuthorView {
    AuthorView {
        run_id: *Uuid::now_v7().as_bytes(),
        task_id: "task-1".to_owned(),
        candidate_bundle_sha256: Sha256Digest([7u8; 32]),
        candidate_tree_sha384: tree_sha,
        eval_utc: EvalUtc("2026-12-20T12:00:00Z".to_owned()),
        requested_suite_id: suite_id.to_owned(),
    }
}

#[test]
fn barrier_schema_rejects_injected_fields() {
    let injected = br#"{
        "run_id": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "task_id": "t1",
        "candidate_bundle_sha256": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "candidate_tree_sha384": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "eval_utc": "2026-12-20T12:00:00Z",
        "requested_suite_id": "s1",
        "holdout_path": "/secret"
    }"#;
    assert_eq!(
        decode_author_view_json(injected),
        Err(OracleError::BarrierSchemaViolation)
    );
}

#[test]
fn happy_path_budget_exhaustion_and_receipt_ack() {
    let dir = std::env::temp_dir().join(format!("srx-oracle-ok-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    std::fs::write(dir.join("main.rs"), b"fn main() {}\n").unwrap_or_else(|e| panic!("write: {e}"));

    let (tree_sha, entries) =
        walk_tree_custody(&dir).unwrap_or_else(|e| panic!("custody walk: {e}"));
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].rel_path, "main.rs");

    let store = Arc::new(OracleStore::open_in_memory(10).unwrap_or_else(|e| panic!("open: {e}")));
    store
        .register_budget("suite-a", [1u8; 16], [2u8; 32], 1, 10)
        .unwrap_or_else(|e| panic!("register: {e}"));
    let barrier = LocalOracleBarrier::new(
        dir.clone(),
        Arc::clone(&store),
        MockProbe {
            clean_ok: true,
            planted_ok: true,
            mutate_file: None,
        },
    );

    let view = make_author_view(tree_sha, "suite-a");
    let auditor = barrier
        .evaluate(view.clone())
        .unwrap_or_else(|e| panic!("evaluate: {e}"));
    assert!(auditor.read_only_verified);
    assert_eq!(auditor.probes_remaining, 0);
    assert_eq!(auditor.pre_tree_sha384, auditor.post_tree_sha384);

    // 2nd evaluate hits budget cap.
    assert_eq!(
        barrier.evaluate(view),
        Err(OracleError::ProbeBudgetExhausted {
            suite_id: "suite-a".to_owned()
        })
    );

    // Receipt pending -> ack is idempotent.
    let pending = barrier
        .pending_receipts(10)
        .unwrap_or_else(|e| panic!("pending: {e}"));
    assert_eq!(pending.len(), 1);
    barrier
        .ack_receipts(&[pending[0].receipt_id])
        .unwrap_or_else(|e| panic!("ack: {e}"));
    assert!(
        barrier
            .pending_receipts(10)
            .unwrap_or_else(|e| panic!("pending2: {e}"))
            .is_empty()
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn crash_recovery_preserves_budget_decrement_and_mirrors_crashed_receipt() {
    let dir = std::env::temp_dir().join(format!("srx-oracle-crash-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let db_path = dir.join("srx-oracle.db");

    {
        let store = OracleStore::open(&db_path, 100).unwrap_or_else(|e| panic!("open1: {e}"));
        store
            .register_budget("suite-c", [1u8; 16], [2u8; 32], 2, 100)
            .unwrap_or_else(|e| panic!("reg: {e}"));
        store
            .insert_raw_reserved_for_test(
                [5u8; 16],
                [6u8; 16],
                "suite-c",
                Sha384Digest([9u8; 48]),
                101,
            )
            .unwrap_or_else(|e| panic!("raw reserved: {e}"));
    }

    // Reopen triggers automatic recovery without refunding consumed probe.
    let reopened = OracleStore::open(&db_path, 200).unwrap_or_else(|e| panic!("open2: {e}"));
    let (consumed, remaining) = reopened
        .budget_status("suite-c")
        .unwrap_or_else(|e| panic!("budget: {e}"));
    assert_eq!(consumed, 1);
    assert_eq!(remaining, 1);

    let pending = reopened
        .pending_receipts(10)
        .unwrap_or_else(|e| panic!("pending: {e}"));
    assert_eq!(pending.len(), 1);
    assert_eq!(
        pending[0].envelope.verdict,
        Verdict::Unknown {
            reason: UnknownReason::InternalError
        }
    );
    assert!(matches!(
        &pending[0].envelope.status,
        VerificationStatus::Error { code, .. } if code == "OracleCrash"
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn inert_detector_mutation_and_symlink_custody_fail_closed() {
    let dir = std::env::temp_dir().join(format!("srx-oracle-sec-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let file = dir.join("code.rs");
    std::fs::write(&file, b"pub fn ok() {}\n").unwrap_or_else(|e| panic!("write: {e}"));
    let (tree_sha, _) = walk_tree_custody(&dir).unwrap_or_else(|e| panic!("custody: {e}"));

    let store = Arc::new(OracleStore::open_in_memory(10).unwrap_or_else(|e| panic!("open: {e}")));
    store
        .register_budget("suite-s", [1u8; 16], [2u8; 32], 5, 10)
        .unwrap_or_else(|e| panic!("reg: {e}"));

    // Inert detector rejected before probe runs.
    let inert_barrier = LocalOracleBarrier::new(
        dir.clone(),
        Arc::clone(&store),
        MockProbe {
            clean_ok: true,
            planted_ok: false,
            mutate_file: None,
        },
    );
    assert!(matches!(
        inert_barrier.evaluate(make_author_view(tree_sha, "suite-s")),
        Err(OracleError::DetectorInert { .. })
    ));

    // Mutating probe triggers ReadOnlyViolation.
    let mut_barrier = LocalOracleBarrier::new(
        dir.clone(),
        Arc::clone(&store),
        MockProbe {
            clean_ok: true,
            planted_ok: true,
            mutate_file: Some(file.clone()),
        },
    );
    assert_eq!(
        mut_barrier.evaluate(make_author_view(tree_sha, "suite-s")),
        Err(OracleError::ReadOnlyViolation)
    );

    // Symlink inside target tree rejected by O_RDONLY | O_NOFOLLOW custody walk.
    #[cfg(unix)]
    {
        let link = dir.join("evil-link");
        std::os::unix::fs::symlink(&file, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            walk_tree_custody(&dir),
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn srx_oracle_cli_self_test_exits_zero() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-oracle"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("run srx-oracle --self-test: {e}"));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("srx-oracle self-test OK"));

    let bad = std::process::Command::new(env!("CARGO_BIN_EXE_srx-oracle"))
        .args(["--self-test", "--extra"])
        .output()
        .unwrap_or_else(|e| panic!("run srx-oracle --self-test --extra: {e}"));
    assert!(!bad.status.success());
}

#[test]
fn strict_utc_json_bounds_failed_probe_bucket_and_db_safety() {
    // Strict RFC 3339 UTC parsing and validation.
    assert!(!EvalUtc("aaaaaaaaaaZ".to_owned()).is_valid_utc());
    assert!(!EvalUtc("2026-02-30T00:00:00Z".to_owned()).is_valid_utc());
    assert!(EvalUtc("2024-02-29T23:59:59.123Z".to_owned()).is_valid_utc());
    assert_eq!(
        EvalUtc("1970-01-01T00:00:00.5Z".to_owned()).parse_rfc3339_utc_ns(),
        Some(500_000_000)
    );

    // Oversized JSON payload and control chars in task_id rejected.
    let huge = vec![b' '; MAX_AUTHOR_VIEW_BYTES + 1];
    assert_eq!(
        decode_author_view_json(&huge),
        Err(OracleError::BarrierSchemaViolation)
    );
    let bad_task = br#"{
        "run_id": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "task_id": "bad\ntask",
        "candidate_bundle_sha256": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "candidate_tree_sha384": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "eval_utc": "2026-12-20T12:00:00Z",
        "requested_suite_id": "s1"
    }"#;
    assert_eq!(
        decode_author_view_json(bad_task),
        Err(OracleError::BarrierSchemaViolation)
    );

    // Failed probe immediately transitions reserved row to crashed without refunding budget.
    struct FailingProbe;
    impl HoldoutProbe for FailingProbe {
        fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
            Ok(ProbeLiveness {
                detector_id: "failing".to_owned(),
                detector_version: "1.0.0".to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            })
        }
        fn run_probe(
            &self,
            _target_root: &Path,
            _view: &AuthorView,
        ) -> Result<ProbeRunOutcome, OracleError> {
            Err(OracleError::IsolationCheckFailed {
                reason: "boom".to_owned(),
            })
        }
    }

    let dir = std::env::temp_dir().join(format!("srx-oracle-fail-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    std::fs::write(dir.join("lib.rs"), b"pub fn x() {}\n").unwrap_or_else(|e| panic!("write: {e}"));
    let (tree_sha, _) = walk_tree_custody(&dir).unwrap_or_else(|e| panic!("custody: {e}"));

    let store = Arc::new(OracleStore::open_in_memory(10).unwrap_or_else(|e| panic!("open: {e}")));
    store
        .register_budget("suite-fail", [1u8; 16], [2u8; 32], 1, 10)
        .unwrap_or_else(|e| panic!("register: {e}"));
    let barrier = LocalOracleBarrier::new(dir.clone(), Arc::clone(&store), FailingProbe);
    assert!(matches!(
        barrier.evaluate(make_author_view(tree_sha, "suite-fail")),
        Err(OracleError::IsolationCheckFailed { .. })
    ));
    let (consumed, remaining) = store
        .budget_status("suite-fail")
        .unwrap_or_else(|e| panic!("budget: {e}"));
    assert_eq!((consumed, remaining), (1, 0));
    let pending = store
        .pending_receipts(10)
        .unwrap_or_else(|e| panic!("pending: {e}"));
    assert_eq!(pending.len(), 1);
    assert!(matches!(
        &pending[0].envelope.status,
        VerificationStatus::Error { code, .. } if code == "OracleProbeError"
    ));

    // NonDeterministic probe persists bucket and caps tier to Heuristic.
    struct NdProbe;
    impl HoldoutProbe for NdProbe {
        fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
            Ok(ProbeLiveness {
                detector_id: "nd".to_owned(),
                detector_version: "1.0.0".to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            })
        }
        fn run_probe(
            &self,
            _target_root: &Path,
            view: &AuthorView,
        ) -> Result<ProbeRunOutcome, OracleError> {
            Ok(ProbeRunOutcome {
                bucket: Bucket::NonDeterministic,
                envelope: VerificationEnvelope {
                    schema_version: ProtoVersion::CURRENT,
                    envelope_id: *Uuid::now_v7().as_bytes(),
                    change_id: ChangeId([0u8; 16]),
                    tree_oid: Oid {
                        algo: RepoHashAlgo::Sha256,
                        bytes: [0u8; 32],
                    },
                    pre_tree_sha384: view.candidate_tree_sha384,
                    post_tree_sha384: view.candidate_tree_sha384,
                    bucket: Bucket::Deterministic,
                    tier: EvidenceTier::FormalProof,
                    status: VerificationStatus::Verified,
                    verdict: Verdict::Pass,
                    verifier_id: "srx-oracle".to_owned(),
                    tool_version: "0.1.0".to_owned(),
                    eval_utc: view.eval_utc.0.clone(),
                    duration_ms: 1,
                    evidence_digest: ContentDigest([0u8; 32]),
                    read_only_verified: true,
                    summary: "nd".to_owned(),
                },
            })
        }
    }

    store
        .register_budget("suite-nd", [1u8; 16], [2u8; 32], 1, 10)
        .unwrap_or_else(|e| panic!("reg nd: {e}"));
    let nd_barrier = LocalOracleBarrier::new(dir.clone(), Arc::clone(&store), NdProbe);
    let nd_out = nd_barrier
        .evaluate(make_author_view(tree_sha, "suite-nd"))
        .unwrap_or_else(|e| panic!("nd eval: {e}"));
    assert_eq!(nd_out.bucket, Bucket::NonDeterministic);
    assert_eq!(nd_out.envelope.tier, EvidenceTier::Heuristic);
    let all_pending = store
        .pending_receipts(10)
        .unwrap_or_else(|e| panic!("all pending: {e}"));
    let nd_receipt = all_pending
        .iter()
        .find(|r| r.suite_id == "suite-nd")
        .unwrap_or_else(|| panic!("expected nd receipt"));
    assert_eq!(nd_receipt.bucket, Bucket::NonDeterministic);

    // complete_probe rejects already-completed and missing receipt IDs.
    assert!(
        store
            .complete_probe(nd_out.receipt_id, tree_sha, true, &nd_out.envelope, 20)
            .is_err()
    );
    assert!(
        store
            .complete_probe([42u8; 16], tree_sha, true, &nd_out.envelope, 20)
            .is_err()
    );

    // OracleStore::open rejects a symlink database path on Unix.
    #[cfg(unix)]
    {
        let real_db = dir.join("real.db");
        std::fs::write(&real_db, b"").unwrap_or_else(|e| panic!("touch db: {e}"));
        let link_db = dir.join("link.db");
        std::os::unix::fs::symlink(&real_db, &link_db)
            .unwrap_or_else(|e| panic!("symlink db: {e}"));
        assert!(matches!(
            OracleStore::open(&link_db, 10),
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
    }

    // walk_tree_custody rejects nesting exceeding MAX_CUSTODY_DEPTH.
    let mut deep = dir.join("depth");
    for i in 0..=(MAX_CUSTODY_DEPTH + 1) {
        deep = deep.join(format!("d{i}"));
    }
    std::fs::create_dir_all(&deep).unwrap_or_else(|e| panic!("mkdir deep: {e}"));
    assert!(matches!(
        walk_tree_custody(&dir.join("depth")),
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_hash_budget_status_eval_ro_violation_and_exhaustion() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-oracle");
    let dir = std::env::temp_dir().join(format!("srx-oracle-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    std::fs::write(ws.join("a.txt"), "hello\n").unwrap_or_else(|e| panic!("write a.txt: {e}"));
    let db = dir.join("oracle.db");

    // hash reports SHA-384 digest and file count.
    let h_out = Command::new(bin)
        .args(["hash", "--workspace", ws.to_str().unwrap_or("."), "--json"])
        .output()
        .unwrap_or_else(|e| panic!("hash spawn: {e}"));
    assert!(h_out.status.success());
    let hj: serde_json::Value =
        serde_json::from_slice(&h_out.stdout).unwrap_or_else(|e| panic!("hash json: {e}"));
    assert_eq!(hj["file_count"], 1);
    assert_eq!(hj["tree_sha384"].as_str().map(str::len), Some(96));

    // init-budget creates suite with max_probes=2.
    let init_out = Command::new(bin)
        .args([
            "init-budget",
            "--db",
            db.to_str().unwrap_or("oracle.db"),
            "--suite",
            "s1",
            "--max-probes",
            "2",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("init-budget spawn: {e}"));
    assert!(init_out.status.success());

    // Passing read-only command returns 0 and decrements budget to 1.
    let eval_ok = Command::new(bin)
        .args([
            "eval",
            "--db",
            db.to_str().unwrap_or("oracle.db"),
            "--workspace",
            ws.to_str().unwrap_or("."),
            "--suite",
            "s1",
            "--task",
            "t1",
            "--cmd",
            if cfg!(windows) {
                "cmd"
            } else {
                "/usr/bin/true"
            },
            "--eval-utc",
            "2026-12-21T00:00:00Z",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("eval_ok spawn: {e}"));
    assert!(
        eval_ok.status.success(),
        "eval_ok stderr: {}",
        String::from_utf8_lossy(&eval_ok.stderr)
    );
    let ej: serde_json::Value =
        serde_json::from_slice(&eval_ok.stdout).unwrap_or_else(|e| panic!("eval json: {e}"));
    assert_eq!(ej["verdict"], "Pass");
    assert_eq!(ej["read_only_verified"], true);
    assert_eq!(ej["probes_remaining"], 1);

    // Mutating probe triggers ReadOnlyViolation and still consumes budget (remaining=0).
    #[cfg(unix)]
    {
        let eval_mut = Command::new(bin)
            .args([
                "eval",
                "--db",
                db.to_str().unwrap_or("oracle.db"),
                "--workspace",
                ws.to_str().unwrap_or("."),
                "--suite",
                "s1",
                "--task",
                "t2",
                "--cmd",
                "/bin/sh",
                "--arg",
                "-c",
                "--arg",
                "echo dirty >> a.txt",
                "--eval-utc",
                "2026-12-21T00:00:01Z",
            ])
            .output()
            .unwrap_or_else(|e| panic!("eval_mut spawn: {e}"));
        assert!(!eval_mut.status.success());
        assert!(
            String::from_utf8_lossy(&eval_mut.stderr).contains("mutated"),
            "unexpected stderr: {}",
            String::from_utf8_lossy(&eval_mut.stderr)
        );
    }

    // status reflects consumed=2, remaining=0 on Unix.
    let st_out = Command::new(bin)
        .args([
            "status",
            "--db",
            db.to_str().unwrap_or("oracle.db"),
            "--suite",
            "s1",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("status spawn: {e}"));
    assert!(st_out.status.success());
    let sj: serde_json::Value =
        serde_json::from_slice(&st_out.stdout).unwrap_or_else(|e| panic!("status json: {e}"));
    assert!(sj.is_object());
    #[cfg(unix)]
    {
        assert_eq!(sj["probes_consumed"], 2);
        assert_eq!(sj["probes_remaining"], 0);

        // Exhausted budget rejects next eval.
        let eval_ex = Command::new(bin)
            .args([
                "eval",
                "--db",
                db.to_str().unwrap_or("oracle.db"),
                "--workspace",
                ws.to_str().unwrap_or("."),
                "--suite",
                "s1",
                "--task",
                "t3",
                "--cmd",
                "/usr/bin/true",
                "--eval-utc",
                "2026-12-21T00:00:02Z",
            ])
            .output()
            .unwrap_or_else(|e| panic!("eval_ex spawn: {e}"));
        assert!(!eval_ex.status.success());
        assert!(String::from_utf8_lossy(&eval_ex.stderr).contains("budget exhausted"));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hardening_blocks_symlink_root_bad_probe_args_and_symlink_db() {
    use srx_oracle::{
        BoundedCommandProbe, MAX_PROBE_ARG_BYTES, MAX_PROBE_ARGS, MAX_PROBE_PROGRAM_BYTES,
    };
    let dir = std::env::temp_dir().join(format!("srx-oracle-hardening-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    let real_ws = dir.join("real-ws");
    let _ = std::fs::create_dir_all(&real_ws);

    let view = AuthorView {
        run_id: *Uuid::now_v7().as_bytes(),
        task_id: "t-hard".to_owned(),
        candidate_tree_sha384: Sha384Digest([0u8; 48]),
        candidate_bundle_sha256: Sha256Digest([0u8; 32]),
        requested_suite_id: "s-hard".to_owned(),
        eval_utc: EvalUtc("2026-12-21T00:00:00Z".to_owned()),
    };

    // Control-char and oversized program rejected before spawn.
    let bad_prog = BoundedCommandProbe::new("/usr/bin/true\n".to_owned(), Vec::new());
    assert!(matches!(
        bad_prog.run_probe(&real_ws, &view),
        Err(OracleError::IsolationCheckFailed { .. })
    ));
    let long_prog = BoundedCommandProbe::new("a".repeat(MAX_PROBE_PROGRAM_BYTES + 1), Vec::new());
    assert!(matches!(
        long_prog.run_probe(&real_ws, &view),
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    // Excessive argument count and oversized argument rejected before spawn.
    let many_args = vec!["x".to_owned(); MAX_PROBE_ARGS + 1];
    assert!(matches!(
        BoundedCommandProbe::new("/usr/bin/true".to_owned(), many_args).run_probe(&real_ws, &view),
        Err(OracleError::IsolationCheckFailed { .. })
    ));
    let big_arg = vec!["y".repeat(MAX_PROBE_ARG_BYTES + 1)];
    assert!(matches!(
        BoundedCommandProbe::new("/usr/bin/true".to_owned(), big_arg).run_probe(&real_ws, &view),
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real_db = dir.join("real.db");
        let _store =
            OracleStore::open(&real_db, 100).unwrap_or_else(|e| panic!("real db open failed: {e}"));
        let link_db = dir.join("link.db");
        symlink(&real_db, &link_db).unwrap_or_else(|e| panic!("symlink db failed: {e}"));
        assert!(OracleStore::open(&link_db, 100).is_err());
        assert!(OracleStore::open_read_only(&link_db).is_err());

        let link_ws = dir.join("link-ws");
        symlink(&real_ws, &link_ws).unwrap_or_else(|e| panic!("symlink ws failed: {e}"));
        assert!(matches!(
            BoundedCommandProbe::new("/usr/bin/true".to_owned(), Vec::new())
                .run_probe(&link_ws, &view),
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
    }

    let _ = std::fs::remove_dir_all(&dir);
}
