//! Integration tests for `srx-debug` (`FF-056`, `V-DBG-01..06`, `V-AGT-19`).

use serde_json::json;
use sha2::{Digest, Sha256};
use srx_debug::{
    AdapterAllowlist, AnsiDebugConsole, BreakpointSpec, ConsoleCategory, DapMessage,
    DapSessionState, DebugController, DebugError, DebugHypothesis, DebugWorkflowScope,
    DisassemblyInstruction, DisassemblyView, HypothesisState, MAX_DAP_FRAME_BYTES, ProbeRecord,
    ProfilerCapture, SOURCE_MARKER_PREFIX, StoredDebugController, build_confined_adapter_plan,
    decode_dap_frame, encode_dap_frame, evaluate_dap_expression_policy,
    is_mutating_or_sensitive_eval,
};
use srx_policy::{CedarPolicyEngine, PolicyContext};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, SurfaceKind, TrustRank,
};
use srx_store::KernelStore;
use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use uuid::Uuid;

fn block_on<F: Future>(fut: F) -> F::Output {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut pinned = Box::pin(fut);
    loop {
        match Pin::as_mut(&mut pinned).poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-debug-test-{label}-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir temp failed: {e}"));
    dir
}

fn base_policy_ctx(session_id: SessionId) -> PolicyContext {
    PolicyContext {
        session_id,
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::OperatorSigned,
        action_risk: ActionRisk::ReadOnly,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: true,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::DesktopGui,
        peer_role: "Operator".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

#[test]
fn dap_framing_round_trip_partial_and_error_guards() {
    let mut session = DapSessionState::new();
    let init = session.build_initialize_request("lldb-dap");
    let encoded = encode_dap_frame(&init).unwrap_or_else(|e| panic!("encode init: {e}"));

    // Partial frame returns Ok(None).
    assert!(
        decode_dap_frame(&encoded[..10])
            .unwrap_or_else(|e| panic!("partial decode: {e}"))
            .is_none()
    );

    // Complete frame round-trips cleanly.
    let (decoded, consumed) = decode_dap_frame(&encoded)
        .unwrap_or_else(|e| panic!("decode init: {e}"))
        .unwrap_or_else(|| panic!("expected complete frame"));
    assert_eq!(consumed, encoded.len());
    assert_eq!(decoded, init);

    // Reject missing Content-Length, malformed header, zero length, and oversize frame.
    assert!(decode_dap_frame(b"Foo: bar\r\n\r\n{}").is_err());
    assert!(decode_dap_frame(b"BadHeaderLine\r\n\r\n{}").is_err());
    assert!(decode_dap_frame(b"Content-Length: 0\r\n\r\n").is_err());
    let huge_hdr = format!("Content-Length: {}\r\n\r\n", MAX_DAP_FRAME_BYTES + 1);
    assert!(decode_dap_frame(huge_hdr.as_bytes()).is_err());
}

#[test]
fn mock_dap_duplex_session_disassembly_and_console_secret_scrubbing() {
    let mut session = DapSessionState::new();
    let mut console = AnsiDebugConsole::new();

    let init_req = session.build_initialize_request("codelldb");
    let _ = encode_dap_frame(&init_req).unwrap_or_else(|e| panic!("encode: {e}"));
    session.apply_response(&DapMessage::Response {
        seq: 1,
        request_seq: 1,
        success: true,
        command: "initialize".to_owned(),
        message: None,
        body: Some(json!({ "supportsLogPoints": true })),
    });
    assert!(session.initialized);

    let bp_req = session.build_set_breakpoints_request(
        "src/main.rs",
        &[BreakpointSpec {
            file_path: "src/main.rs".to_owned(),
            line: 12,
            condition: None,
            log_message: Some("req={req_id}".to_owned()),
        }],
    );
    let _ = encode_dap_frame(&bp_req).unwrap_or_else(|e| panic!("encode bp: {e}"));
    session.apply_response(&DapMessage::Response {
        seq: 2,
        request_seq: 2,
        success: true,
        command: "setBreakpoints".to_owned(),
        message: None,
        body: Some(json!({ "breakpoints": [{ "id": 7, "verified": true }] })),
    });
    assert!(session.breakpoints["src/main.rs"][0].verified);
    assert_eq!(session.breakpoints["src/main.rs"][0].id, 7);

    // Output event containing ANSI SGR, malicious OSC/Bidi, and live-looking secrets.
    let gh_tok = format!("{}{}", "ghp_", "0123456789abcdefghijklmnopqrstuvwxyz");
    let sk_tok = format!("{}{}", "sk-ant-", "api03-abcdefghijklmnopqrstuvwx");
    let raw = format!(
        "\x1b[32mOK\x1b[0m \x1b]0;pwn\x07\u{202E}token={gh_tok} Bearer secretJwt123 key={sk_tok} password=hunter2\n"
    );
    let entry = console.push(ConsoleCategory::Stdout, &raw, 1_000);
    assert!(entry.redacted_secrets >= 3);
    assert!(entry.display_text.contains("\x1b[32mOK\x1b[0m"));
    assert!(!entry.display_text.contains("pwn"));
    assert!(!entry.display_text.contains('\u{202E}'));

    let prompt_export = console.export_for_agent_prompt(16);
    for leak in [
        &gh_tok,
        &sk_tok,
        "secretJwt123",
        "hunter2",
        "\x1b[32m",
        "pwn",
    ] {
        assert!(!prompt_export.contains(leak), "prompt leaked: {leak}");
    }
    assert!(prompt_export.contains("[REDACTED:SRX]"));

    // Disassembly formatting strips control escapes and marks PC + breakpoint.
    let disasm_req = session.build_disassemble_request("0x1000", 0, 2);
    let _ = encode_dap_frame(&disasm_req).unwrap_or_else(|e| panic!("encode disasm: {e}"));
    let view = DisassemblyView::new(vec![
        DisassemblyInstruction {
            address: 0x1000,
            opcode_bytes: vec![0x48, 0x89, 0xe5],
            mnemonic: "mov\x1b[31m".to_owned(),
            operands: "rbp, rsp".to_owned(),
            symbol: Some("main".to_owned()),
            source_file: Some("src/main.rs".to_owned()),
            source_line: Some(12),
            is_current_pc: true,
            has_breakpoint: true,
        },
        DisassemblyInstruction {
            address: 0x1003,
            opcode_bytes: vec![0xc3],
            mnemonic: "ret".to_owned(),
            operands: String::new(),
            symbol: None,
            source_file: None,
            source_line: None,
            is_current_pc: false,
            has_breakpoint: false,
        },
    ]);
    let lines = view.format_lines();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with(">● 0x0000000000001000"));
    assert!(lines[0].contains("48 89 e5"));
    assert!(lines[0].contains("mov rbp, rsp  ; main @ src/main.rs:12"));
    assert!(!lines[0].contains('\x1b'));
    assert!(lines[1].starts_with("   0x0000000000001003"));

    // Safe detach enforces terminateDebuggee: false.
    let detach = session.build_safe_detach_request();
    if let DapMessage::Request {
        command, arguments, ..
    } = detach
    {
        assert_eq!(command, "disconnect");
        assert_eq!(
            arguments.and_then(|v| v.get("terminateDebuggee").cloned()),
            Some(json!(false))
        );
    } else {
        panic!("expected disconnect request");
    }
    session.apply_event(&DapMessage::Event {
        seq: 3,
        event: "terminated".to_owned(),
        body: None,
    });
    assert!(session.terminated);
}

#[test]
fn adapter_allowlist_sandbox_confinement_and_eval_policy_gate() {
    let dir = temp_dir("sandbox");
    let ws = dir.join("ws");
    fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));

    // Reject shell interpreter and unallowlisted executable.
    let evil = dir.join("evil-dap");
    fs::write(&evil, b"fake").unwrap_or_else(|e| panic!("write evil: {e}"));
    let sh_path = dir.join("sh");
    fs::write(&sh_path, b"fake-sh").unwrap_or_else(|e| panic!("write sh: {e}"));
    let allowlist = AdapterAllowlist::default_allowlist();
    assert!(matches!(
        allowlist.validate(&evil),
        Err(DebugError::AdapterNotAllowlisted(_))
    ));
    assert!(matches!(
        allowlist.validate(&sh_path),
        Err(DebugError::AdapterNotAllowlisted(_))
    ));
    assert!(matches!(
        allowlist.validate(&dir.join("../evil-dap")),
        Err(DebugError::AdapterNotAllowlisted(_))
    ));

    // Reject symlinked adapter binary even when pinned.
    let pinned_bin = dir.join("mock-dap");
    let payload = b"#!/mock-dap\n";
    fs::write(&pinned_bin, payload).unwrap_or_else(|e| panic!("write mock: {e}"));
    let expected_sha: [u8; 32] = Sha256::digest(payload).into();
    let pinned_allowlist = allowlist.with_pinned_executable(pinned_bin.clone(), Some(expected_sha));

    #[cfg(unix)]
    {
        let link = dir.join("lldb-dap");
        std::os::unix::fs::symlink(&pinned_bin, &link)
            .unwrap_or_else(|e| panic!("symlink adapter: {e}"));
        assert!(matches!(
            pinned_allowlist.validate(&link),
            Err(DebugError::AdapterNotAllowlisted(_))
        ));
    }

    // Valid pinned adapter produces workspace-confined JailPlan with network denied in AirgapLocal.
    let plan = build_confined_adapter_plan(
        &ws,
        &pinned_bin,
        &["--stdio".to_owned()],
        SandboxTier::Tier2OsSandbox,
        EgressTier::AirgapLocal,
        &pinned_allowlist,
    )
    .unwrap_or_else(|e| panic!("build plan failed: {e}"));
    assert!(plan.jail_plan.deny_network);
    assert!(plan.jail_plan.stdio_piped);
    assert!(plan.jail_plan.use_seatbelt_if_available);

    // Reject Tier3Unsandboxed debug adapter launch.
    assert!(matches!(
        build_confined_adapter_plan(
            &ws,
            &pinned_bin,
            &[],
            SandboxTier::Tier3WorktreeOnly,
            EgressTier::AirgapLocal,
            &pinned_allowlist,
        ),
        Err(DebugError::PolicyDenied(_))
    ));

    // V-DBG-06 & V-AGT-19: Mutating and file-read eval expressions blocked without approval.
    assert!(is_mutating_or_sensitive_eval("x = 42"));
    assert!(is_mutating_or_sensitive_eval("open('/etc/passwd').read()"));
    assert!(!is_mutating_or_sensitive_eval("count == 3"));
    assert!(!is_mutating_or_sensitive_eval("req.user_id"));

    let engine = CedarPolicyEngine::new([0u8; 32]).unwrap_or_else(|e| panic!("cedar init: {e}"));
    let ctx = base_policy_ctx(SessionId([1u8; 16]));
    assert!(matches!(
        evaluate_dap_expression_policy("x = 1", false, &engine, &ctx, 1_000),
        Err(DebugError::EvalMutationDenied(_))
    ));
    assert!(matches!(
        evaluate_dap_expression_policy("open('/etc/passwd')", false, &engine, &ctx, 1_000),
        Err(DebugError::EvalMutationDenied(_))
    ));
    assert!(evaluate_dap_expression_policy("req.user_id", false, &engine, &ctx, 1_000).is_ok());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn v_dbg_01_02_03_04_05_crash_recovery_promotion_gate_profiler_and_scope() {
    // V-DBG-04 & V-DBG-05: Default workflow stays idle (0 MB, no hypothesis gate).
    let mut scope = DebugWorkflowScope::default();
    assert!(!scope.require_hypothesis_before_edit());
    assert!(!scope.is_dap_spawned());
    assert!(scope.mark_dap_spawned().is_err());
    scope.enter_debug_mode();
    assert!(scope.require_hypothesis_before_edit());
    assert!(scope.mark_dap_spawned().is_ok());

    let dir = temp_dir("store");
    let ws = dir.join("ws");
    let cas = dir.join("cas");
    fs::create_dir_all(ws.join("src")).unwrap_or_else(|e| panic!("mkdir src: {e}"));
    let target_file = ws.join("src/app.rs");
    let original_src =
        "fn run() {\n    let x = 1;\n    let y = x + 2;\n    println!(\"{y}\");\n}\n";
    fs::write(&target_file, original_src).unwrap_or_else(|e| panic!("write app.rs: {e}"));

    let db_path = dir.join("srx-kernel.db");
    let session = SessionId([0x42u8; 16]);
    let fake_key = format!("{}{}", "AKIA", "IOSFODNN7EXAMPLE");

    // First process instance: register hypotheses and attach 3 active probes (2 source markers + 1 logpoint).
    {
        let store =
            Arc::new(KernelStore::open(&db_path).unwrap_or_else(|e| panic!("open db: {e}")));
        let ctrl = StoredDebugController::new(store, ws.clone(), cas.clone())
            .unwrap_or_else(|e| panic!("new ctrl: {e}"));

        block_on(ctrl.register_hypotheses(
            session,
            vec![DebugHypothesis {
                id: "hyp-overflow".to_owned(),
                summary: format!("off-by-one when key={fake_key}"),
                state: HypothesisState::Proposed,
                probe_ids: vec![[1u8; 16]],
                evidence_count: 1,
            }],
        ))
        .unwrap_or_else(|e| panic!("register_hypotheses: {e}"));

        let hyps = ctrl
            .list_hypotheses(session)
            .unwrap_or_else(|e| panic!("list hyps: {e}"));
        assert_eq!(hyps.len(), 1);
        assert!(!hyps[0].statement.contains(&fake_key));
        assert!(hyps[0].statement.contains("[REDACTED:SRX]"));

        // Reject traversal and symlink escape on attach_probe.
        assert!(matches!(
            block_on(ctrl.attach_probe(ProbeRecord {
                probe_id: [9u8; 16],
                session,
                file_id: "../../etc/passwd".to_owned(),
                line: 1,
                expression: "x".to_owned(),
                is_source_marker: true,
                removed: false,
            })),
            Err(DebugError::WorkspaceEscape(_))
        ));

        #[cfg(unix)]
        {
            let outside = dir.join("outside.rs");
            fs::write(&outside, "fn evil() {}\n").unwrap_or_else(|e| panic!("write outside: {e}"));
            std::os::unix::fs::symlink(&outside, ws.join("src/link.rs"))
                .unwrap_or_else(|e| panic!("symlink: {e}"));
            assert!(matches!(
                block_on(ctrl.attach_probe(ProbeRecord {
                    probe_id: [8u8; 16],
                    session,
                    file_id: "src/link.rs".to_owned(),
                    line: 1,
                    expression: "x".to_owned(),
                    is_source_marker: true,
                    removed: false,
                })),
                Err(DebugError::WorkspaceEscape(_))
            ));
        }

        for (idx, is_marker) in [(1u8, true), (2u8, true), (3u8, false)] {
            block_on(ctrl.attach_probe(ProbeRecord {
                probe_id: [idx; 16],
                session,
                file_id: "src/app.rs".to_owned(),
                line: 2,
                expression: format!("probe_{idx}"),
                is_source_marker: is_marker,
                removed: false,
            }))
            .unwrap_or_else(|e| panic!("attach_probe {idx}: {e}"));
        }

        let mutated =
            fs::read_to_string(&target_file).unwrap_or_else(|e| panic!("read mutated: {e}"));
        assert!(mutated.contains(SOURCE_MARKER_PREFIX));

        // V-DBG-02: Promotion gate fails closed with 3 active probes.
        assert_eq!(
            block_on(ctrl.verify_zero_active_probes(session)),
            Err(DebugError::ActiveProbesRemain { count: 3 })
        );
    }

    // V-DBG-01: Simulate crash/restart with fresh controller against the same DB.
    {
        let store =
            Arc::new(KernelStore::open(&db_path).unwrap_or_else(|e| panic!("reopen db: {e}")));
        let restarted = StoredDebugController::new(store, ws, cas)
            .unwrap_or_else(|e| panic!("restarted ctrl: {e}"));

        let reaped = block_on(restarted.cleanup_session_probes(session))
            .unwrap_or_else(|e| panic!("cleanup: {e}"));
        assert_eq!(reaped, 3);
        assert!(block_on(restarted.verify_zero_active_probes(session)).is_ok());

        let restored =
            fs::read_to_string(&target_file).unwrap_or_else(|e| panic!("read restored: {e}"));
        assert_eq!(restored, original_src);

        // V-DBG-03: Capture collapsed-stacks profiler artifact in CAS.
        let stacks = format!(
            "main;worker;db_query 120\nmain;worker;hash_scan 45\nmain;auth;key={fake_key} 5\n"
        );
        let cap = restarted
            .capture_collapsed_stacks_profile(&stacks, 2_500, 4_096, 123_456_789)
            .unwrap_or_else(|e| panic!("capture profile: {e}"));
        assert_eq!(cap.format, ProfilerCapture::COLLAPSED_STACKS);
        assert_eq!(cap.duration_ms, 2_500);
        assert_eq!(cap.alloc_delta_bytes, 4_096);
        assert_eq!(cap.captured_ns, 123_456_789);
        assert!(!cap.top_frames.is_empty());
        assert!(cap.top_frames[0].starts_with("db_query (120)"));
        assert!(!cap.top_frames.iter().any(|f| f.contains(&fake_key)));
    }

    let _ = fs::remove_dir_all(&dir);
}
