#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security and operational hardening integration tests for `srx-agent`.

use serde_json::json;
use srx_agent::{
    AgentCodemodeClient, BuiltinWorkspaceTools, CheckpointLedger, HashAnchoredEdit,
    MAX_CHECKPOINT_ENTRIES, MAX_PTC_HOST_CALLS, MAX_PTC_INSTRUCTION_STEPS, MAX_PTC_WALL_TIMEOUT_MS,
    MAX_USAGE_FIELD_BYTES, MIN_PTC_HEAP_BYTES, MemoryCasStore, UsageSourceTool,
    apply_hash_anchored_edit, compute_line_anchor, parse_usage_log_file, parse_usage_log_str,
};
use srx_proto::SessionId;
use srx_wit::{
    CodemodeIpcResponse, CodemodePlan, CodemodeStep, PtcLimits, PtcOutcome, WitCapability, WitError,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-agent-harden-{label}-{nanos}-{seq}"));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir temp failed: {e}"));
    dir
}

#[test]
fn codemode_validates_limits_plan_metadata_resume_json_and_scrubs_responses()
-> Result<(), Box<dyn std::error::Error>> {
    let client = AgentCodemodeClient::new();
    let sid = SessionId([0x09u8; 16]);
    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let valid_plan = CodemodePlan {
        plan_id: "safe-plan".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: cap,
            tool_name: "read_file".to_owned(),
            args_json: json!({ "path": "Cargo.toml" }),
            bind_output_as: Some("out".to_owned()),
            requires_approval: false,
        }],
    };

    // Out-of-range PtcLimits must fail closed.
    let bad_limits = [
        PtcLimits {
            max_instruction_steps: 0,
            ..PtcLimits::default()
        },
        PtcLimits {
            max_instruction_steps: MAX_PTC_INSTRUCTION_STEPS + 1,
            ..PtcLimits::default()
        },
        PtcLimits {
            max_heap_bytes: MIN_PTC_HEAP_BYTES - 1,
            ..PtcLimits::default()
        },
        PtcLimits {
            wall_timeout_ms: MAX_PTC_WALL_TIMEOUT_MS + 1,
            ..PtcLimits::default()
        },
        PtcLimits {
            max_host_calls: MAX_PTC_HOST_CALLS + 1,
            ..PtcLimits::default()
        },
    ];
    for lim in bad_limits {
        assert!(matches!(
            client.encode_run_plan(sid, valid_plan.clone(), lim),
            Err(WitError::InvalidCodemodePlan(_))
        ));
    }

    // Control characters and secrets in metadata fields fail closed.
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut ctrl_plan = valid_plan.clone();
    ctrl_plan.plan_id = "bad\nplan".to_owned();
    assert!(
        client
            .encode_run_plan(sid, ctrl_plan, PtcLimits::default())
            .is_err()
    );
    let mut secret_bind = valid_plan;
    secret_bind.steps[0].bind_output_as = Some(fake_gh.clone());
    assert!(
        client
            .encode_run_plan(sid, secret_bind, PtcLimits::default())
            .is_err()
    );

    // ResumeCheckpoint rejects empty checkpoint, non-JSON reply, and secret in checkpoint.
    assert!(
        client
            .encode_resume_checkpoint(sid, Vec::new(), b"{}".to_vec(), PtcLimits::default())
            .is_err()
    );
    assert!(
        client
            .encode_resume_checkpoint(
                sid,
                b"ckpt-ok".to_vec(),
                b"not-json".to_vec(),
                PtcLimits::default()
            )
            .is_err()
    );
    assert!(
        client
            .encode_resume_checkpoint(
                sid,
                fake_gh.as_bytes().to_vec(),
                b"{}".to_vec(),
                PtcLimits::default()
            )
            .is_err()
    );
    assert!(
        client
            .encode_resume_checkpoint(
                sid,
                b"ckpt-ok".to_vec(),
                br#"{"ok":true}"#.to_vec(),
                PtcLimits::default()
            )
            .is_ok()
    );

    // Decoded Completed output and Err message scrub leaked secrets.
    let completed = serde_json::to_vec(&CodemodeIpcResponse::Ok {
        outcome: PtcOutcome::Completed {
            output_json: format!(r#"{{"tok":"{fake_gh}"}}"#).into_bytes(),
            steps_used: 1,
        },
    })?;
    match client.decode_response(&completed)? {
        PtcOutcome::Completed { output_json, .. } => {
            let text = String::from_utf8(output_json)?;
            assert!(!text.contains(&fake_gh));
            assert!(text.contains("[REDACTED:SRX]"));
        }
        other => panic!("unexpected outcome: {other:?}"),
    }

    let err_resp = serde_json::to_vec(&CodemodeIpcResponse::Err {
        message: format!("boom {fake_gh}"),
    })?;
    match client.decode_response(&err_resp) {
        Err(WitError::InvalidCodemodePlan(msg)) => {
            assert!(!msg.contains(&fake_gh));
            assert!(msg.contains("[REDACTED:SRX]"));
        }
        other => panic!("expected scrubbed error, got: {other:?}"),
    }
    Ok(())
}

#[test]
fn cas_and_checkpoint_ledger_enforce_bounds_and_path_hygiene()
-> Result<(), Box<dyn std::error::Error>> {
    let cas = MemoryCasStore::new();
    let mut ledger = CheckpointLedger::new();
    assert!(ledger.record(&cas, 1, "", b"x").is_err());
    assert!(ledger.record(&cas, 1, "bad\npath", b"x").is_err());

    for i in 0..MAX_CHECKPOINT_ENTRIES {
        ledger.record(&cas, 1, format!("f-{i}.rs"), b"same")?;
    }
    assert!(ledger.record(&cas, 1, "overflow.rs", b"same").is_err());
    Ok(())
}

#[test]
fn hash_anchored_edit_preserves_crlf_line_endings() -> Result<(), Box<dyn std::error::Error>> {
    let orig = "line one\r\nline two\r\nline three\r\n";
    let (hash, tag) = compute_line_anchor("line two");
    let edit = HashAnchoredEdit {
        file_id: "win.txt".to_owned(),
        start_line: 2,
        end_line: 2,
        expected_line_hash: hash,
        expected_tag: tag,
        replacement: "line TWO".to_owned(),
    };
    let out = apply_hash_anchored_edit(orig, &edit, 0).map_err(|(e, _, _)| e)?;
    assert_eq!(
        out.updated_content,
        "line one\r\nline TWO\r\nline three\r\n"
    );
    Ok(())
}

#[test]
fn workspace_tools_block_backslash_protected_writes_symlink_root_and_cmd_arg_flood()
-> Result<(), Box<dyn std::error::Error>> {
    let ws = temp_dir("ws");
    fs::write(ws.join("AGENTS.md"), "rules\n")?;
    fs::write(ws.join("ok.rs"), "fn main() {}\n")?;

    #[cfg(unix)]
    {
        let link = temp_dir("link-parent").join("ws-link");
        std::os::unix::fs::symlink(&ws, &link)?;
        assert!(BuiltinWorkspaceTools::new(&link).is_err());
        let _ = link.parent().map(fs::remove_dir_all);
    }

    let mut tools = BuiltinWorkspaceTools::new(&ws)?;
    assert!(tools.confine_path("foo\\..\\bar", false).is_err());
    assert!(tools.confine_path(".git\\config", false).is_err());

    let (ok_w, msg_w) = tools.execute(
        1,
        "write_file",
        &json!({ "path": "AGENTS.md", "content": "hacked" }),
    );
    assert!(!ok_w);
    assert!(msg_w.contains("protected path write denied"));

    let (_h, tag) = compute_line_anchor("rules");
    let tag_s = std::str::from_utf8(&tag)?;
    let (ok_e, msg_e) = tools.execute(
        1,
        "edit_file",
        &json!({ "path": "AGENTS.md", "line": 1, "anchor": tag_s, "replacement": "hacked" }),
    );
    assert!(!ok_e);
    assert!(msg_e.contains("protected path write denied"));

    let (ok_p, msg_p) = tools.execute(
        1,
        "apply_patch",
        &json!({ "path": "AGENTS.md", "old_text": "rules", "new_text": "hacked" }),
    );
    assert!(!ok_p);
    assert!(msg_p.contains("protected path write denied"));
    assert_eq!(fs::read_to_string(ws.join("AGENTS.md"))?, "rules\n");

    // Script extensions and argument floods rejected before runner dispatch.
    for prog in ["evil.ps1", "evil.vbs", "evil.com"] {
        let (ok, _) = tools.execute(1, "run_command", &json!({ "program": prog, "args": [] }));
        assert!(!ok, "expected {prog} denied");
    }
    let too_many_args: Vec<&str> = vec!["a"; 129];
    let (ok_cnt, _) = tools.execute(
        1,
        "run_command",
        &json!({ "program": "echo", "args": too_many_args }),
    );
    assert!(!ok_cnt);
    let huge_arg = "x".repeat(16 * 1024 + 1);
    let (ok_len, _) = tools.execute(
        1,
        "run_command",
        &json!({ "program": "echo", "args": [huge_arg] }),
    );
    assert!(!ok_len);

    let _ = fs::remove_dir_all(&ws);
    Ok(())
}

#[test]
fn usage_parser_bounds_fields_guards_cost_overflow_and_opens_nofollow()
-> Result<(), Box<dyn std::error::Error>> {
    let long_session = format!("sess\u{0007}{}", "a".repeat(MAX_USAGE_FIELD_BYTES + 80));
    let long_model = format!("mod\u{001b}{}", "m".repeat(MAX_USAGE_FIELD_BYTES + 80));
    let ndjson = serde_json::json!({
        "session_id": long_session,
        "model": long_model,
        "cost_usd": 1e30,
        "usage": { "input_tokens": 10, "output_tokens": 20 }
    })
    .to_string();

    let rep = parse_usage_log_str(UsageSourceTool::Claude, &ndjson);
    assert_eq!(rep.events.len(), 1);
    let ev = &rep.events[0];
    assert_eq!(ev.estimated_usd_micros, 0);
    assert!(ev.session_key.len() <= MAX_USAGE_FIELD_BYTES);
    assert!(ev.model_id.len() <= MAX_USAGE_FIELD_BYTES);
    assert!(!ev.session_key.chars().any(char::is_control));
    assert!(!ev.model_id.chars().any(char::is_control));

    let dir = temp_dir("usage");
    let log = dir.join("usage.ndjson");
    fs::write(&log, format!("{ndjson}\n"))?;
    let from_file = parse_usage_log_file(UsageSourceTool::Claude, &log)?;
    assert_eq!(from_file.events.len(), 1);

    #[cfg(unix)]
    {
        let link = dir.join("usage-link.ndjson");
        std::os::unix::fs::symlink(&log, &link)?;
        assert!(parse_usage_log_file(UsageSourceTool::Claude, &link).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
