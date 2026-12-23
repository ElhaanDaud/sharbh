#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

#[cfg(unix)]
use srx_oracle::{AuthorView, EvalUtc, LocalOracleBarrier, OracleBarrier, walk_tree_custody};
use srx_oracle::{
    BoundedCommandProbe, MAX_PROBE_OUTPUT_BYTES, MAX_PROBE_TIMEOUT_MS, OracleError, OracleStore,
};
#[cfg(unix)]
use srx_proto::Sha256Digest;
use std::path::PathBuf;
use std::process::Command;
#[cfg(unix)]
use std::sync::Arc;
use uuid::Uuid;

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-oh-{label}-{}", Uuid::now_v7()));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("create temp dir failed: {e}");
    }
    dir
}

fn path_str(path: &std::path::Path) -> &str {
    match path.to_str() {
        Some(s) => s,
        None => panic!("temp path must be valid UTF-8"),
    }
}

#[test]
fn open_read_only_rejects_missing_symlink_uninitialized_and_tampered_schema() {
    let dir = make_temp_dir("ro");

    // Missing path fails closed and is not created.
    let missing = dir.join("missing.db");
    let res = OracleStore::open_read_only(&missing);
    assert!(matches!(res, Err(OracleError::IsolationCheckFailed { .. })));
    assert!(!missing.exists());

    // Valid initialized DB with two suites.
    let valid_db = dir.join("valid.db");
    let store = match OracleStore::open(&valid_db, 100) {
        Ok(s) => s,
        Err(e) => panic!("open valid db: {e}"),
    };
    if let Err(e) = store.register_budget("suite-a", [1u8; 16], [2u8; 32], 3, 100) {
        panic!("register suite-a: {e}");
    }
    if let Err(e) = store.register_budget("suite-b", [3u8; 16], [4u8; 32], 2, 100) {
        panic!("register suite-b: {e}");
    }
    if let Err(e) = store.insert_raw_reserved_for_test(
        [10u8; 16],
        [11u8; 16],
        "suite-a",
        srx_proto::Sha384Digest([0u8; 48]),
        101,
    ) {
        panic!("insert suite-a reserved: {e}");
    }
    if let Err(e) = store.recover_stale_reserved(102) {
        panic!("recover suite-a: {e}");
    }
    drop(store);

    // Symlink to valid DB is rejected.
    #[cfg(unix)]
    {
        let link = dir.join("link.db");
        if let Err(e) = std::os::unix::fs::symlink(&valid_db, &link) {
            panic!("symlink db: {e}");
        }
        let link_res = OracleStore::open_read_only(&link);
        assert!(matches!(
            link_res,
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
    }

    // Uninitialized SQLite file (user_version = 0) is rejected.
    let uninit_db = dir.join("uninit.db");
    match rusqlite::Connection::open(&uninit_db) {
        Ok(conn) => {
            if let Err(e) = conn.execute_batch("CREATE TABLE junk (x INTEGER);") {
                panic!("create junk table: {e}");
            }
        }
        Err(e) => panic!("open uninit db: {e}"),
    }
    let uninit_res = OracleStore::open_read_only(&uninit_db);
    assert!(matches!(
        uninit_res,
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    // Tampered DB missing detector_liveness table is rejected.
    let tampered_db = dir.join("tampered.db");
    if let Err(e) = std::fs::copy(&valid_db, &tampered_db) {
        panic!("copy tampered db: {e}");
    }
    match rusqlite::Connection::open(&tampered_db) {
        Ok(conn) => {
            if let Err(e) = conn.execute_batch("DROP TABLE detector_liveness;") {
                panic!("drop detector_liveness: {e}");
            }
        }
        Err(e) => panic!("open tampered db: {e}"),
    }
    let tampered_res = OracleStore::open_read_only(&tampered_db);
    assert!(matches!(
        tampered_res,
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    // Valid DB opens read-only and returns suite-isolated pending receipts.
    let ro = match OracleStore::open_read_only(&valid_db) {
        Ok(s) => s,
        Err(e) => panic!("open read-only valid db: {e}"),
    };
    let status_a = match ro.budget_status("suite-a") {
        Ok(s) => s,
        Err(e) => panic!("budget_status suite-a: {e}"),
    };
    assert_eq!(status_a, (1, 2));
    let pending_a = match ro.pending_receipts_for_suite("suite-a", 16) {
        Ok(p) => p,
        Err(e) => panic!("pending suite-a: {e}"),
    };
    assert_eq!(pending_a.len(), 1);
    let pending_b = match ro.pending_receipts_for_suite("suite-b", 16) {
        Ok(p) => p,
        Err(e) => panic!("pending suite-b: {e}"),
    };
    assert!(pending_b.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bounded_command_probe_rejects_invalid_bounds_and_enforces_timeout_and_output_cap() {
    assert!(
        BoundedCommandProbe::new("true".to_owned(), Vec::new())
            .with_timeout_ms(0)
            .is_err()
    );
    assert!(
        BoundedCommandProbe::new("true".to_owned(), Vec::new())
            .with_timeout_ms(MAX_PROBE_TIMEOUT_MS + 1)
            .is_err()
    );
    assert!(
        BoundedCommandProbe::new("true".to_owned(), Vec::new())
            .with_max_output_bytes(512)
            .is_err()
    );
    assert!(
        BoundedCommandProbe::new("true".to_owned(), Vec::new())
            .with_max_output_bytes(MAX_PROBE_OUTPUT_BYTES + 1)
            .is_err()
    );

    #[cfg(unix)]
    {
        let dir = make_temp_dir("probe");
        let ws = dir.join("ws");
        if let Err(e) = std::fs::create_dir_all(&ws) {
            panic!("mkdir ws: {e}");
        }
        if let Err(e) = std::fs::write(ws.join("a.txt"), b"ok\n") {
            panic!("write a.txt: {e}");
        }
        let (tree_sha, _) = match walk_tree_custody(&ws) {
            Ok(v) => v,
            Err(e) => panic!("walk_tree_custody: {e}"),
        };

        let store = match OracleStore::open_in_memory(100) {
            Ok(s) => Arc::new(s),
            Err(e) => panic!("open_in_memory: {e}"),
        };
        if let Err(e) = store.register_budget("s1", [1u8; 16], [2u8; 32], 2, 100) {
            panic!("register_budget: {e}");
        }

        // Timeout test: /bin/sleep 5 capped at 100 ms.
        let timeout_probe =
            match BoundedCommandProbe::new("/bin/sleep".to_owned(), vec!["5".to_owned()])
                .with_timeout_ms(100)
            {
                Ok(p) => p,
                Err(e) => panic!("build timeout probe: {e}"),
            };
        let barrier = LocalOracleBarrier::new(ws.clone(), Arc::clone(&store), timeout_probe);
        let mut bundle_sha = [0u8; 32];
        bundle_sha.copy_from_slice(&tree_sha.0[..32]);
        let view1 = AuthorView {
            run_id: *Uuid::now_v7().as_bytes(),
            task_id: "t-timeout".to_owned(),
            candidate_bundle_sha256: Sha256Digest(bundle_sha),
            candidate_tree_sha384: tree_sha,
            eval_utc: EvalUtc("2026-12-21T00:00:00Z".to_owned()),
            requested_suite_id: "s1".to_owned(),
        };
        let started = std::time::Instant::now();
        let err1 = barrier.evaluate(view1);
        assert!(started.elapsed() < std::time::Duration::from_secs(4));
        match err1 {
            Err(OracleError::IsolationCheckFailed { reason }) => {
                assert!(reason.contains("timed out"), "unexpected reason: {reason}");
            }
            other => panic!("expected timeout IsolationCheckFailed, got {other:?}"),
        }
        let status_after_1 = match store.budget_status("s1") {
            Ok(s) => s,
            Err(e) => panic!("budget_status after timeout: {e}"),
        };
        assert_eq!(status_after_1, (1, 1));
        let pending_after_1 = match store.pending_receipts_for_suite("s1", 16) {
            Ok(p) => p,
            Err(e) => panic!("pending after timeout: {e}"),
        };
        assert_eq!(pending_after_1.len(), 1);

        // Output-cap test: emit 32 KiB with max_output_bytes = 2048.
        let flood_probe = match BoundedCommandProbe::new(
            "/bin/sh".to_owned(),
            vec![
                "-c".to_owned(),
                "dd if=/dev/zero bs=1024 count=32 2>/dev/null".to_owned(),
            ],
        )
        .with_max_output_bytes(2048)
        {
            Ok(p) => p,
            Err(e) => panic!("build flood probe: {e}"),
        };
        let barrier2 = LocalOracleBarrier::new(ws, Arc::clone(&store), flood_probe);
        let view2 = AuthorView {
            run_id: *Uuid::now_v7().as_bytes(),
            task_id: "t-flood".to_owned(),
            candidate_bundle_sha256: Sha256Digest(bundle_sha),
            candidate_tree_sha384: tree_sha,
            eval_utc: EvalUtc("2026-12-21T00:00:01Z".to_owned()),
            requested_suite_id: "s1".to_owned(),
        };
        match barrier2.evaluate(view2) {
            Err(OracleError::IsolationCheckFailed { reason }) => {
                assert!(
                    reason.contains("output limit"),
                    "unexpected reason: {reason}"
                );
            }
            other => panic!("expected output limit IsolationCheckFailed, got {other:?}"),
        }
        let status_after_2 = match store.budget_status("s1") {
            Ok(s) => s,
            Err(e) => panic!("budget_status after flood: {e}"),
        };
        assert_eq!(status_after_2, (2, 0));
        let pending_after_2 = match store.pending_receipts_for_suite("s1", 16) {
            Ok(p) => p,
            Err(e) => panic!("pending after flood: {e}"),
        };
        assert_eq!(pending_after_2.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn cli_receipts_ack_read_only_status_and_strict_flags() {
    let bin = env!("CARGO_BIN_EXE_srx-oracle");
    let dir = make_temp_dir("cli");
    let ws = dir.join("ws");
    if let Err(e) = std::fs::create_dir_all(&ws) {
        panic!("mkdir ws: {e}");
    }
    if let Err(e) = std::fs::write(ws.join("a.txt"), b"hello\n") {
        panic!("write a.txt: {e}");
    }
    let db = dir.join("oracle.db");
    let missing_db = dir.join("missing.db");

    // status on missing DB fails and must not create the file.
    let miss = match Command::new(bin)
        .args(["status", "--db", path_str(&missing_db), "--suite", "s1"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("status missing spawn: {e}"),
    };
    assert!(!miss.status.success());
    assert!(!missing_db.exists());

    // Duplicate flag and invalid receipt-id fail non-zero.
    let dup = match Command::new(bin)
        .args(["status", "--db", "a", "--db", "b", "--suite", "s1"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("status dup spawn: {e}"),
    };
    assert!(!dup.status.success());

    let bad_hex = match Command::new(bin)
        .args([
            "ack-receipts",
            "--db",
            path_str(&db),
            "--receipt-id",
            "nothex",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("ack bad hex spawn: {e}"),
    };
    assert!(!bad_hex.status.success());

    // init-budget -> eval (pass) -> status -> receipts -> ack-receipts -> receipts.
    let init = match Command::new(bin)
        .args([
            "init-budget",
            "--db",
            path_str(&db),
            "--suite",
            "s1",
            "--max-probes",
            "2",
            "--json",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("init-budget spawn: {e}"),
    };
    assert!(init.status.success());

    let pass_cmd = if cfg!(windows) {
        "cmd"
    } else {
        "/usr/bin/true"
    };
    let eval_ok = match Command::new(bin)
        .args([
            "eval",
            "--db",
            path_str(&db),
            "--workspace",
            path_str(&ws),
            "--suite",
            "s1",
            "--task",
            "t1",
            "--cmd",
            pass_cmd,
            "--eval-utc",
            "2026-12-21T00:00:00Z",
            "--json",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("eval ok spawn: {e}"),
    };
    assert!(eval_ok.status.success());

    let st1 = match Command::new(bin)
        .args(["status", "--db", path_str(&db), "--suite", "s1", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("status 1 spawn: {e}"),
    };
    assert!(st1.status.success());
    let sj1: serde_json::Value = match serde_json::from_slice(&st1.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse status 1 json: {e}"),
    };
    assert_eq!(sj1["probes_consumed"], 1);
    assert_eq!(sj1["probes_remaining"], 1);
    assert_eq!(sj1["pending_receipts"], 1);

    let rc1 = match Command::new(bin)
        .args(["receipts", "--db", path_str(&db), "--suite", "s1", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("receipts 1 spawn: {e}"),
    };
    assert!(rc1.status.success());
    let rj1: serde_json::Value = match serde_json::from_slice(&rc1.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse receipts 1 json: {e}"),
    };
    assert_eq!(rj1["count"], 1);
    let receipt_id = match rj1["receipts"][0]["receipt_id"].as_str() {
        Some(s) => s.to_owned(),
        None => panic!("missing receipt_id string"),
    };
    assert_eq!(receipt_id.len(), 32);

    let ack = match Command::new(bin)
        .args([
            "ack-receipts",
            "--db",
            path_str(&db),
            "--receipt-id",
            &receipt_id,
            "--json",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("ack spawn: {e}"),
    };
    assert!(ack.status.success());
    let aj: serde_json::Value = match serde_json::from_slice(&ack.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse ack json: {e}"),
    };
    assert_eq!(aj["acknowledged"], 1);

    let rc2 = match Command::new(bin)
        .args(["receipts", "--db", path_str(&db), "--suite", "s1", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("receipts 2 spawn: {e}"),
    };
    assert!(rc2.status.success());
    let rj2: serde_json::Value = match serde_json::from_slice(&rc2.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse receipts 2 json: {e}"),
    };
    assert_eq!(rj2["count"], 0);

    let st2 = match Command::new(bin)
        .args(["status", "--db", path_str(&db), "--suite", "s1", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("status 2 spawn: {e}"),
    };
    assert!(st2.status.success());
    let sj2: serde_json::Value = match serde_json::from_slice(&st2.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse status 2 json: {e}"),
    };
    assert_eq!(sj2["pending_receipts"], 0);

    #[cfg(unix)]
    {
        let eval_to = match Command::new(bin)
            .args([
                "eval",
                "--db",
                path_str(&db),
                "--workspace",
                path_str(&ws),
                "--suite",
                "s1",
                "--task",
                "t2",
                "--cmd",
                "/bin/sleep",
                "--arg",
                "5",
                "--timeout-ms",
                "100",
                "--eval-utc",
                "2026-12-21T00:00:01Z",
            ])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("eval timeout spawn: {e}"),
        };
        assert!(!eval_to.status.success());
        let stderr = String::from_utf8_lossy(&eval_to.stderr);
        assert!(stderr.contains("timed out"), "unexpected stderr: {stderr}");

        let st3 = match Command::new(bin)
            .args(["status", "--db", path_str(&db), "--suite", "s1", "--json"])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("status 3 spawn: {e}"),
        };
        assert!(st3.status.success());
        let sj3: serde_json::Value = match serde_json::from_slice(&st3.stdout) {
            Ok(v) => v,
            Err(e) => panic!("parse status 3 json: {e}"),
        };
        assert_eq!(sj3["probes_consumed"], 2);
        assert_eq!(sj3["probes_remaining"], 0);
        assert_eq!(sj3["pending_receipts"], 1);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deep_oracle_bidi_sidecar_schema_and_probe_hardening() {
    use srx_oracle::{HoldoutProbe, ProbeLiveness, decode_author_view_json};

    // decode_author_view_json rejects BiDi/ZWSP identifiers and invalid eval_utc.
    for (task_id, suite_id, eval_utc) in [
        ("task\u{202E}1", "s1", "2026-12-23T00:00:00Z"),
        ("task-1", "s\u{200B}1", "2026-12-23T00:00:00Z"),
        ("task-1", "s1", "2026-02-30T00:00:00Z"),
        ("task-1", "s1", "not-rfc3339"),
    ] {
        let payload = serde_json::json!({
            "run_id": vec![1u8; 16],
            "task_id": task_id,
            "candidate_bundle_sha256": vec![0u8; 32],
            "candidate_tree_sha384": vec![0u8; 48],
            "eval_utc": eval_utc,
            "requested_suite_id": suite_id,
        });
        let raw = serde_json::to_vec(&payload).unwrap_or_else(|e| panic!("ser: {e}"));
        assert_eq!(
            decode_author_view_json(&raw),
            Err(OracleError::BarrierSchemaViolation),
            "expected BarrierSchemaViolation for ({task_id:?}, {suite_id:?}, {eval_utc:?})"
        );
    }

    let dir = make_temp_dir("deep");

    // OracleStore::open and open_read_only reject parent traversal and BiDi paths.
    assert!(OracleStore::open(std::path::Path::new("../bad.db"), 1).is_err());
    assert!(OracleStore::open_read_only(std::path::Path::new("../bad.db")).is_err());
    assert!(OracleStore::open(&dir.join("bad\u{202E}.db"), 1).is_err());
    assert!(OracleStore::open_read_only(&dir.join("bad\u{202E}.db")).is_err());

    // Tampered user_version = 1 DB missing a table fails closed on OracleStore::open too.
    let valid_db = dir.join("valid.db");
    let store = OracleStore::open(&valid_db, 100).unwrap_or_else(|e| panic!("open valid: {e}"));
    assert_eq!(
        store.budget_status("suite\u{202E}bad"),
        Err(OracleError::BarrierSchemaViolation)
    );
    assert_eq!(
        store.record_liveness(
            &ProbeLiveness {
                detector_id: "det\u{200B}1".to_owned(),
                detector_version: "1.0.0".to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            },
            100
        ),
        Err(OracleError::BarrierSchemaViolation)
    );
    drop(store);

    let tampered_db = dir.join("tampered.db");
    std::fs::copy(&valid_db, &tampered_db).unwrap_or_else(|e| panic!("copy tampered: {e}"));
    let conn = rusqlite::Connection::open(&tampered_db).unwrap_or_else(|e| panic!("open rw: {e}"));
    conn.execute_batch("DROP TABLE detector_liveness;")
        .unwrap_or_else(|e| panic!("drop table: {e}"));
    drop(conn);
    assert!(matches!(
        OracleStore::open(&tampered_db, 101),
        Err(OracleError::IsolationCheckFailed { .. })
    ));

    // Symlink -journal sidecar is rejected on open and open_read_only (Unix).
    #[cfg(unix)]
    {
        let target = dir.join("journal_target");
        std::fs::write(&target, b"fake").unwrap_or_else(|e| panic!("write target: {e}"));
        let journal_link = dir.join("valid.db-journal");
        std::os::unix::fs::symlink(&target, &journal_link)
            .unwrap_or_else(|e| panic!("symlink journal: {e}"));
        assert!(matches!(
            OracleStore::open(&valid_db, 102),
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
        assert!(matches!(
            OracleStore::open_read_only(&valid_db),
            Err(OracleError::CustodySymlinkRejected { .. })
        ));
        let _ = std::fs::remove_file(&journal_link);
    }

    // walk_tree_custody rejects BiDi in root path and BiDi filename inside workspace.
    assert!(srx_oracle::walk_tree_custody(&dir.join("ws\u{202E}bad")).is_err());
    let ws = dir.join("ws_bidi");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws_bidi: {e}"));
    std::fs::write(ws.join("a\u{202E}txt"), b"x").unwrap_or_else(|e| panic!("write bidi: {e}"));
    assert!(matches!(
        srx_oracle::walk_tree_custody(&ws),
        Err(OracleError::CustodySymlinkRejected { .. })
    ));

    // BoundedCommandProbe rejects BiDi/ZWSP in program/args and parent traversal in target_root.
    let view = srx_oracle::AuthorView {
        run_id: [2u8; 16],
        task_id: "t-1".to_owned(),
        candidate_bundle_sha256: srx_proto::Sha256Digest([0u8; 32]),
        candidate_tree_sha384: srx_proto::Sha384Digest([0u8; 48]),
        eval_utc: srx_oracle::EvalUtc("2026-12-23T00:00:00Z".to_owned()),
        requested_suite_id: "s1".to_owned(),
    };
    let clean_ws = dir.join("ws_clean");
    std::fs::create_dir_all(&clean_ws).unwrap_or_else(|e| panic!("mkdir clean_ws: {e}"));
    assert!(
        BoundedCommandProbe::new("tr\u{202E}ue".to_owned(), Vec::new())
            .run_probe(&clean_ws, &view)
            .is_err()
    );
    assert!(
        BoundedCommandProbe::new("true".to_owned(), vec!["a\u{200B}b".to_owned()])
            .run_probe(&clean_ws, &view)
            .is_err()
    );
    assert!(
        BoundedCommandProbe::new("true".to_owned(), Vec::new())
            .run_probe(std::path::Path::new("../outside"), &view)
            .is_err()
    );

    let _ = std::fs::remove_dir_all(&dir);
}
