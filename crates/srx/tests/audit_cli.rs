//! Integration tests for read-only `srx audit verify` and `srx audit tail` CLI subcommands.

use serde_json::Value;
use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, OutboxSeq};
use srx_store::AuditStore;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

#[test]
fn audit_cli_help_lists_verify_and_tail() {
    let out = Command::new(srx_bin())
        .args(["audit", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("run srx audit --help failed: {e}"));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("verify"), "stdout={stdout}");
    assert!(stdout.contains("tail"), "stdout={stdout}");
}

#[test]
fn audit_cli_verify_tail_scrub_symlink_and_tamper_detection() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-ac-{nanos}"));
    let missing_dir = std::env::temp_dir().join(format!("sx-ac-miss-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&missing_dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    let db_path = dir.join("srx-audit.db");

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())
            .unwrap_or_else(|e| panic!("open audit db: {e}"));
        let events = [
            (
                AuditCategory::PolicyDecision,
                "actor-1",
                "{\"ok\":true}".to_owned(),
            ),
            (
                AuditCategory::WorkerHealth,
                "actor-2",
                format!("{{\"token\":\"{FAKE_SECRET}\"}}"),
            ),
            (
                AuditCategory::PolicyDecision,
                "actor-3",
                "{\"ok\":false}".to_owned(),
            ),
        ];
        for (idx, (cat, actor, payload)) in events.into_iter().enumerate() {
            let entry = AuditOutboxEntry {
                outbox_seq: OutboxSeq((idx + 1) as u64),
                event_id: Uuid::now_v7(),
                category: cat,
                actor: actor.to_owned(),
                payload_jcs: payload,
                created_ns: (idx as i64) + 1000,
            };
            let _ = store
                .append_idempotent(&entry)
                .unwrap_or_else(|e| panic!("append {idx}: {e}"));
        }
    }

    // Verify succeeds and reports exact counts + 64-char hex head hash.
    let verify_out = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("srx audit verify failed: {e}"));
    assert!(
        verify_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let v: Value =
        serde_json::from_slice(&verify_out.stdout).unwrap_or_else(|e| panic!("verify json: {e}"));
    assert_eq!(v["ok"], true);
    assert_eq!(v["tables"], 7);
    assert_eq!(v["triggers"], 14);
    assert_eq!(v["verified"], 3);
    assert_eq!(v["head_seq"], 3);
    assert_eq!(v["head_hash"].as_str().map(str::len), Some(64));

    // Tail limit=2 returns ascending seq [2, 3] and scrubs fake secret.
    let tail_out = Command::new(srx_bin())
        .args(["audit", "tail", "--state-dir"])
        .arg(&dir)
        .args(["--limit", "2", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("srx audit tail failed: {e}"));
    assert!(tail_out.status.success());
    let tail_text = String::from_utf8_lossy(&tail_out.stdout);
    assert!(
        !tail_text.contains(FAKE_SECRET),
        "secret leaked: {tail_text}"
    );
    let t: Value = serde_json::from_str(&tail_text).unwrap_or_else(|e| panic!("tail json: {e}"));
    assert_eq!(t["count"], 2);
    assert_eq!(t["events"][0]["seq"], 2);
    assert_eq!(t["events"][1]["seq"], 3);

    // Category filter returns only the 2 PolicyDecision rows.
    let cat_out = Command::new(srx_bin())
        .args(["audit", "tail", "--state-dir"])
        .arg(&dir)
        .args(["--category", "PolicyDecision", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("srx audit tail category failed: {e}"));
    assert!(cat_out.status.success());
    let c: Value =
        serde_json::from_slice(&cat_out.stdout).unwrap_or_else(|e| panic!("cat json: {e}"));
    assert_eq!(c["count"], 2);

    // Missing directory fails closed without creating a DB.
    let miss_out = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir"])
        .arg(&missing_dir)
        .output()
        .unwrap_or_else(|e| panic!("srx audit verify missing failed: {e}"));
    assert!(!miss_out.status.success());
    assert!(!missing_dir.exists());

    // Symlinked DB fails closed on Unix.
    #[cfg(unix)]
    {
        let sym_dir = std::env::temp_dir().join(format!("sx-ac-sym-{nanos}"));
        let _ = fs::remove_dir_all(&sym_dir);
        fs::create_dir_all(&sym_dir).unwrap_or_else(|e| panic!("mkdir sym: {e}"));
        std::os::unix::fs::symlink(&db_path, sym_dir.join("srx-audit.db"))
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        let sym_out = Command::new(srx_bin())
            .args(["audit", "verify", "--state-dir"])
            .arg(&sym_dir)
            .output()
            .unwrap_or_else(|e| panic!("srx audit verify sym failed: {e}"));
        assert!(!sym_out.status.success());
        let _ = fs::remove_dir_all(&sym_dir);
    }

    // Tamper detection: drop abort trigger, mutate row 2 actor, confirm verify exits non-zero.
    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())
            .unwrap_or_else(|e| panic!("reopen for tamper: {e}"));
        let _ = store
            .execute_raw("DROP TRIGGER trg_audit_no_update;")
            .unwrap_or_else(|e| panic!("drop trigger: {e}"));
        let _ = store
            .execute_raw("UPDATE audit_events SET actor = 'tampered' WHERE seq = 2;")
            .unwrap_or_else(|e| panic!("tamper update: {e}"));
    }
    let tamper_out = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir"])
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("srx audit verify tampered failed: {e}"));
    assert!(
        !tamper_out.status.success(),
        "expected tamper check to fail"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn srx_audit_cli_sanitizes_terminal_escapes_and_rejects_bad_ranges_and_traversal() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-ac-san-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let db_path = dir.join("srx-audit.db");

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())
            .unwrap_or_else(|e| panic!("open: {e}"));
        // Control characters in actor are rejected at write time by AuditStore.
        let bad_actor = AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::WorkerHealth,
            actor: "act\x1b[31m\u{202E}or".to_owned(),
            payload_jcs: "{\"msg\":\"ok\"}".to_owned(),
            created_ns: 99,
        };
        assert!(store.append_idempotent(&bad_actor).is_err());

        // BiDi format characters in actor are rejected at write time by AuditStore (a944f448).
        let bidi_actor = AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::WorkerHealth,
            actor: "act\u{202E}or".to_owned(),
            payload_jcs: "{\"msg\":\"ok\"}".to_owned(),
            created_ns: 100,
        };
        assert!(store.append_idempotent(&bidi_actor).is_err());

        // BiDi and OSC escape sequences in payload_jcs must be stripped by audit tail.
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::WorkerHealth,
            actor: "actor".to_owned(),
            payload_jcs: "{\"msg\":\"ok\u{202E}\\u001b]52;c;abcd\\u0007\"}".to_owned(),
            created_ns: 100,
        };
        let _ = store
            .append_idempotent(&entry)
            .unwrap_or_else(|e| panic!("append: {e}"));
        // Append a raw ESC OSC sequence directly inside payload_jcs.
        let osc_entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(2),
            event_id: Uuid::now_v7(),
            category: AuditCategory::WorkerHealth,
            actor: "osc".to_owned(),
            payload_jcs: "hi\x1b]52;c;payload\x07end".to_owned(),
            created_ns: 101,
        };
        let _ = store
            .append_idempotent(&osc_entry)
            .unwrap_or_else(|e| panic!("append osc: {e}"));
    }

    let tail_out = Command::new(srx_bin())
        .args(["audit", "tail", "--state-dir"])
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("tail: {e}"));
    assert!(tail_out.status.success());
    let text = String::from_utf8_lossy(&tail_out.stdout);
    assert!(!text.contains('\x1b'), "ESC leaked: {text:?}");
    assert!(!text.contains('\x07'), "BEL leaked: {text:?}");
    assert!(!text.contains('\u{202E}'), "BiDi RLO leaked: {text:?}");

    let bad_range = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir"])
        .arg(&dir)
        .args(["--from-seq", "5", "--to-seq", "2"])
        .output()
        .unwrap_or_else(|e| panic!("bad range: {e}"));
    assert!(!bad_range.status.success());

    let bad_dir = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir", "/tmp/../etc"])
        .output()
        .unwrap_or_else(|e| panic!("bad dir: {e}"));
    assert!(!bad_dir.status.success());

    let _ = fs::remove_dir_all(&dir);
}
