//! Security and operational hardening integration tests for `srx-debug`.

use serde_json::json;
#[cfg(unix)]
use sha2::{Digest, Sha256};
use srx_debug::{
    AdapterAllowlist, BreakpointSpec, DapMessage, DapSessionState, DebugController, DebugError,
    DisassemblyInstruction, DisassemblyView, MAX_DAP_FRAME_BYTES, MAX_DAP_HEADERS,
    MAX_PROFILER_STACKS_BYTES, ProbeRecord, SOURCE_MARKER_PREFIX, StoredDebugController,
    decode_dap_frame, encode_dap_frame, is_mutating_or_sensitive_eval, read_dap_frame_from_reader,
    scrub_debug_secrets,
};
use srx_policy::LinearSecretMatcher;
use srx_proto::SessionId;
use srx_store::KernelStore;
use std::fs;
use std::future::Future;
use std::io::Cursor;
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
    let dir = std::env::temp_dir().join(format!("srx-debug-harden-{label}-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir temp failed: {e}"));
    dir
}

#[test]
fn dap_rejects_duplicate_content_length_and_header_flood() {
    let dup = b"Content-Length: 2\r\ncontent-length: 2\r\n\r\n{}";
    assert!(matches!(
        decode_dap_frame(dup),
        Err(DebugError::InvalidFrame(msg)) if msg.contains("duplicate")
    ));
    let mut dup_reader = Cursor::new(dup.as_slice());
    assert!(matches!(
        read_dap_frame_from_reader(&mut dup_reader),
        Err(DebugError::InvalidFrame(msg)) if msg.contains("duplicate")
    ));

    let mut flood = String::from("Content-Length: 2\r\n");
    for i in 0..MAX_DAP_HEADERS {
        flood.push_str(&format!("X-Extra-{i}: v\r\n"));
    }
    flood.push_str("\r\n{}");
    assert!(matches!(
        decode_dap_frame(flood.as_bytes()),
        Err(DebugError::InvalidFrame(msg)) if msg.contains("header count")
    ));
    let mut flood_reader = Cursor::new(flood.as_bytes());
    assert!(matches!(
        read_dap_frame_from_reader(&mut flood_reader),
        Err(DebugError::InvalidFrame(msg)) if msg.contains("header count")
    ));
}

#[test]
fn dap_stream_reader_round_trips_back_to_back_and_rejects_bad_frames() {
    let mut session = DapSessionState::new();
    let req1 = session.build_initialize_request("lldb-dap");
    let req2 = session.build_safe_detach_request();
    let mut wire = encode_dap_frame(&req1).unwrap_or_else(|e| panic!("encode 1: {e}"));
    wire.extend_from_slice(&encode_dap_frame(&req2).unwrap_or_else(|e| panic!("encode 2: {e}")));

    let mut reader = Cursor::new(wire);
    assert_eq!(
        read_dap_frame_from_reader(&mut reader).unwrap_or_else(|e| panic!("read 1: {e}")),
        Some(req1)
    );
    assert_eq!(
        read_dap_frame_from_reader(&mut reader).unwrap_or_else(|e| panic!("read 2: {e}")),
        Some(req2)
    );
    assert_eq!(
        read_dap_frame_from_reader(&mut reader).unwrap_or_else(|e| panic!("read eof: {e}")),
        None
    );

    // Truncated header, truncated body, and oversize Content-Length must fail closed.
    let mut trunc_hdr = Cursor::new(b"Content-Length: 10".as_slice());
    assert!(read_dap_frame_from_reader(&mut trunc_hdr).is_err());
    let mut trunc_body = Cursor::new(b"Content-Length: 10\r\n\r\n{}".as_slice());
    assert!(read_dap_frame_from_reader(&mut trunc_body).is_err());
    let huge = format!("Content-Length: {}\r\n\r\n", MAX_DAP_FRAME_BYTES + 1);
    let mut huge_reader = Cursor::new(huge.as_bytes());
    assert!(read_dap_frame_from_reader(&mut huge_reader).is_err());
}

#[test]
fn dap_set_breakpoints_correlates_out_of_order_responses_by_request_seq() {
    let mut session = DapSessionState::new();
    let req_a = session.build_set_breakpoints_request(
        "src/a.rs",
        &[BreakpointSpec {
            file_path: "src/a.rs".to_owned(),
            line: 10,
            condition: None,
            log_message: None,
        }],
    );
    let req_b = session.build_set_breakpoints_request(
        "src/b.rs",
        &[BreakpointSpec {
            file_path: "src/b.rs".to_owned(),
            line: 20,
            condition: None,
            log_message: None,
        }],
    );

    let seq_a = match req_a {
        DapMessage::Request { seq, .. } => seq,
        _ => panic!("expected request A"),
    };
    let seq_b = match req_b {
        DapMessage::Request { seq, .. } => seq,
        _ => panic!("expected request B"),
    };

    // Apply B first, then A (out-of-order).
    session.apply_response(&DapMessage::Response {
        seq: 100,
        request_seq: seq_b,
        success: true,
        command: "setBreakpoints".to_owned(),
        message: None,
        body: Some(json!({ "breakpoints": [{ "id": 222, "verified": true }] })),
    });
    assert!(
        !session.breakpoints["src/a.rs"][0].verified,
        "a.rs must remain unverified until its own request_seq arrives"
    );
    assert!(session.breakpoints["src/b.rs"][0].verified);
    assert_eq!(session.breakpoints["src/b.rs"][0].id, 222);

    session.apply_response(&DapMessage::Response {
        seq: 101,
        request_seq: seq_a,
        success: true,
        command: "setBreakpoints".to_owned(),
        message: None,
        body: Some(json!({ "breakpoints": [{ "id": 111, "verified": true }] })),
    });
    assert!(session.breakpoints["src/a.rs"][0].verified);
    assert_eq!(session.breakpoints["src/a.rs"][0].id, 111);
    assert_eq!(session.breakpoints["src/b.rs"][0].id, 222);
}

#[test]
fn disasm_and_scrubber_redact_mixed_case_headers_jwts_and_symbols() {
    let matcher = LinearSecretMatcher::new();
    let jwt = concat!(
        "eyJhbGciOiJIUzI1NiJ9",
        ".",
        "eyJzdWIiOiIxMjM0NTY3ODkwIn0",
        ".",
        "SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c"
    );
    let raw = format!(
        "BEARER tokOne BaSiC tokTwo authorization=rawAuth session=sess123 jwt=rawJwt x-api-key: hdrKey authorization: Bearer tokThree {jwt}"
    );
    let (scrubbed, count) = scrub_debug_secrets(&matcher, &raw);
    assert!(
        count >= 7,
        "expected >= 7 redactions, got {count}: {scrubbed}"
    );
    for secret in [
        "tokOne", "tokTwo", "rawAuth", "sess123", "rawJwt", "hdrKey", "tokThree", jwt,
    ] {
        assert!(
            !scrubbed.contains(secret),
            "secret `{secret}` leaked in: {scrubbed}"
        );
    }
    assert!(scrubbed.contains("authorization: Bearer [REDACTED:SRX]"));

    let view = DisassemblyView::new(vec![DisassemblyInstruction {
        address: 0x401000,
        opcode_bytes: vec![0x90],
        mnemonic: "mov".to_owned(),
        operands: "rax, token=opSecretValue".to_owned(),
        symbol: Some(format!("auth_sym_{jwt}")),
        source_file: Some("src/auth.rs?api_key=fileSecretValue".to_owned()),
        source_line: Some(42),
        is_current_pc: true,
        has_breakpoint: false,
    }]);
    let lines = view.format_lines();
    assert_eq!(lines.len(), 1);
    for secret in ["opSecretValue", "fileSecretValue", jwt] {
        assert!(
            !lines[0].contains(secret),
            "disasm leaked `{secret}`: {}",
            lines[0]
        );
    }
    assert!(lines[0].contains("[REDACTED:SRX]"));
}

#[test]
fn eval_gate_catches_expanded_and_whitespace_obfuscated_vectors() {
    let blocked = [
        "count++",
        "ptr--",
        "set\tx 1",
        "call\nfoo()",
        "delete\tptr",
        "poke 0x10 0",
        "Command::new(\"ls\")",
        "std::process::Command",
        "Runtime.exec(\"id\")",
        "subprocess.run(['ls'])",
        "unsafe { *p = 1 }",
        "ptr::write(p, 1)",
        "libc::system(c)",
        "require('child_process')",
        "import('fs')",
        "fetch('http://127.0.0.1')",
        "curl http://example.invalid",
        "wget http://example.invalid",
        "bash -c id",
        "sh -c id",
    ];
    for expr in blocked {
        assert!(
            is_mutating_or_sensitive_eval(expr),
            "expected eval vector to be blocked: {expr:?}"
        );
    }

    let allowed = [
        "a == b",
        "x != y",
        "items.len()",
        "user.id >= 10",
        "idx <= 5",
    ];
    for expr in allowed {
        assert!(
            !is_mutating_or_sensitive_eval(expr),
            "expected pure read expr to be allowed: {expr:?}"
        );
    }
}

#[test]
fn adapter_allowlist_checks_sha256_and_unix_permissions() {
    let dir = temp_dir("allowlist");
    let adapter = dir.join("custom-dap");
    let bytes = b"fake-dap-binary-v1";
    fs::write(&adapter, bytes).unwrap_or_else(|e| panic!("write adapter: {e}"));
    let bad_sha = [0xAAu8; 32];

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let good_sha: [u8; 32] = Sha256::digest(bytes).into();
        fs::set_permissions(&adapter, fs::Permissions::from_mode(0o664))
            .unwrap_or_else(|e| panic!("chmod 0664: {e}"));
        let al = AdapterAllowlist::default_allowlist()
            .with_pinned_executable(adapter.clone(), Some(good_sha));
        assert!(al.validate(&adapter).is_err(), "group-writable must fail");

        fs::set_permissions(&adapter, fs::Permissions::from_mode(0o666))
            .unwrap_or_else(|e| panic!("chmod 0666: {e}"));
        assert!(al.validate(&adapter).is_err(), "world-writable must fail");

        fs::set_permissions(&adapter, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod 0755: {e}"));
        assert!(al.validate(&adapter).is_ok(), "0755 valid digest must pass");

        let al_allow = AdapterAllowlist::default_allowlist();
        let named = dir.join("lldb-dap");
        fs::write(&named, bytes).unwrap_or_else(|e| panic!("write lldb-dap: {e}"));
        fs::set_permissions(&named, fs::Permissions::from_mode(0o666))
            .unwrap_or_else(|e| panic!("chmod 0666: {e}"));
        assert!(
            al_allow.validate(&named).is_err(),
            "world-writable allowlisted basename must fail"
        );
        fs::set_permissions(&named, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod 0755: {e}"));
        assert!(al_allow.validate(&named).is_ok());
    }

    let al_bad = AdapterAllowlist::default_allowlist()
        .with_pinned_executable(adapter.clone(), Some(bad_sha));
    assert!(al_bad.validate(&adapter).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn store_preserves_crlf_blocks_marker_injection_rolls_back_and_guards_cas() {
    let dir = temp_dir("store");
    let ws = dir.join("ws");
    let cas = dir.join("cas");
    fs::create_dir_all(ws.join("src")).unwrap_or_else(|e| panic!("mkdir ws: {e}"));

    let crlf_path = ws.join("src/crlf.rs");
    let crlf_orig = "fn main() {\r\n    let x = 1;\r\n}\r\n";
    fs::write(&crlf_path, crlf_orig).unwrap_or_else(|e| panic!("write crlf: {e}"));

    let db_path = dir.join("srx-kernel.db");
    let store = Arc::new(KernelStore::open(&db_path).unwrap_or_else(|e| panic!("open db: {e}")));
    let ctrl = StoredDebugController::new(store, ws.clone(), cas.clone())
        .unwrap_or_else(|e| panic!("new ctrl: {e}"));
    let session = SessionId(*Uuid::now_v7().as_bytes());

    // 1. Newline injection inside probe expression must stay on a single comment line.
    block_on(ctrl.attach_probe(ProbeRecord {
        probe_id: [0x10; 16],
        session,
        file_id: "src/crlf.rs".to_owned(),
        line: 2,
        expression: "ok\nfn injected() {}\r\n".to_owned(),
        is_source_marker: true,
        removed: false,
    }))
    .unwrap_or_else(|e| panic!("attach marker: {e}"));

    let mutated = fs::read_to_string(&crlf_path).unwrap_or_else(|e| panic!("read mutated: {e}"));
    assert_eq!(mutated.lines().count(), 4, "must add exactly one line");
    assert!(mutated.contains(SOURCE_MARKER_PREFIX));
    assert!(mutated.contains("\r\n"));

    // 2. Cleanup restores exact original CRLF bytes.
    let reaped =
        block_on(ctrl.cleanup_session_probes(session)).unwrap_or_else(|e| panic!("cleanup: {e}"));
    assert_eq!(reaped, 1);
    let restored = fs::read_to_string(&crlf_path).unwrap_or_else(|e| panic!("read restored: {e}"));
    assert_eq!(restored, crlf_orig);

    // 3. Duplicate probe_id DB failure rolls back newly written source marker on disk.
    let dup_id = [0x20; 16];
    block_on(ctrl.attach_probe(ProbeRecord {
        probe_id: dup_id,
        session,
        file_id: "src/crlf.rs".to_owned(),
        line: 2,
        expression: "logpoint".to_owned(),
        is_source_marker: false,
        removed: false,
    }))
    .unwrap_or_else(|e| panic!("attach first probe: {e}"));
    assert!(
        block_on(ctrl.attach_probe(ProbeRecord {
            probe_id: dup_id,
            session,
            file_id: "src/crlf.rs".to_owned(),
            line: 2,
            expression: "should_rollback".to_owned(),
            is_source_marker: true,
            removed: false,
        }))
        .is_err()
    );
    let after_rollback =
        fs::read_to_string(&crlf_path).unwrap_or_else(|e| panic!("read rollback: {e}"));
    assert_eq!(after_rollback, crlf_orig);

    // 4. Unparseable collapsed-stacks payload fails AND leaves zero files in cas_dir.
    assert!(
        ctrl.capture_collapsed_stacks_profile("not a valid stack sample\nfoo bar\n", 10, 0, 1)
            .is_err()
    );
    let entries: Vec<_> = fs::read_dir(&cas)
        .unwrap_or_else(|e| panic!("read cas: {e}"))
        .collect();
    assert!(
        entries.is_empty(),
        "invalid stacks must leave cas_dir empty"
    );

    // 5. Oversize collapsed-stacks payload is rejected before writing.
    let huge = "a ".repeat(MAX_PROFILER_STACKS_BYTES / 2 + 16);
    assert!(
        ctrl.capture_collapsed_stacks_profile(&huge, 10, 0, 1)
            .is_err()
    );

    // 6. Valid capture creates a 0600 non-symlink .collapsed file in cas_dir.
    let cap = ctrl
        .capture_collapsed_stacks_profile("main;worker 55\n", 500, 1024, 99)
        .unwrap_or_else(|e| panic!("capture valid: {e}"));
    let hex: String = cap
        .capture_id
        .0
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let cas_file = cas.join(format!("{hex}.collapsed"));
    let meta = fs::symlink_metadata(&cas_file).unwrap_or_else(|e| panic!("stat cas file: {e}"));
    assert!(!meta.file_type().is_symlink() && meta.file_type().is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    }

    // 7. Symlinked cas_dir is rejected by StoredDebugController::new.
    #[cfg(unix)]
    {
        let cas_link = dir.join("cas-link");
        std::os::unix::fs::symlink(&cas, &cas_link).unwrap_or_else(|e| panic!("symlink cas: {e}"));
        let store2 =
            Arc::new(KernelStore::open(&db_path).unwrap_or_else(|e| panic!("reopen db: {e}")));
        assert!(StoredDebugController::new(store2, ws, cas_link).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deep_ansi_eval_dap_and_store_hardening_guards() {
    use srx_debug::{
        AnsiDebugConsole, ConsoleCategory, DebugHypothesis, HypothesisState, MAX_ADAPTER_ARGS,
        MAX_DAP_EVAL_BYTES, MAX_HYPOTHESES_PER_BATCH, build_confined_adapter_plan,
        evaluate_dap_expression_policy,
    };
    use srx_policy::{CedarPolicyEngine, PolicyContext};
    use srx_proto::{ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SurfaceKind};

    // 1. SGR-split secret smuggling, C1 escapes, and zero-width/BiDi stripping.
    let mut console = AnsiDebugConsole::new();
    let entry1 = console.push(
        ConsoleCategory::Stdout,
        "ghp_\x1b[31mabcdefghijklmnopqrstuvwxyz1234567890",
        10,
    );
    assert!(!entry1.display_text.contains("abcdefghijklmnopqrstuvwxyz"));
    assert!(!entry1.plain_text.contains("abcdefghijklmnopqrstuvwxyz"));
    assert!(entry1.display_text.contains("[REDACTED:SRX]"));

    let entry2 = console.push(
        ConsoleCategory::Stdout,
        "Bearer \x1b[0mtokSplitSecret\u{009B}31m\u{009D}0;evil\x07ok",
        11,
    );
    assert!(!entry2.display_text.contains("tokSplitSecret"));
    assert!(!entry2.display_text.contains("evil"));
    assert!(!entry2.plain_text.contains("evil"));

    let entry3 = console.push(
        ConsoleCategory::Stdout,
        "ghp_\u{200B}abcdefghijklmnopqrstuvwxyz1234567890",
        12,
    );
    assert!(!entry3.plain_text.contains("abcdefghijklmnopqrstuvwxyz"));

    // 2. Eval gate catches zero-width/BiDi, space-before-paren, and expanded primitives.
    for bad_expr in [
        "ev\u{200B}al(\"x\")",
        "os.sy\u{202E}stem(\"id\")",
        "eval (\"x\")",
        "system (\"id\")",
        "open (\"/etc/passwd\")",
        "__import__(\"os\")",
        "memory write 0x0 1",
        "std::env::vars()",
        ".aws",
        "id_ed25519",
    ] {
        assert!(
            is_mutating_or_sensitive_eval(bad_expr),
            "expected eval guard to block {bad_expr:?}"
        );
    }
    assert!(!is_mutating_or_sensitive_eval("a == b"));
    assert!(!is_mutating_or_sensitive_eval("items.len()"));

    // 3. evaluate_dap_expression_policy rejects oversize and BiDi expressions.
    let engine = CedarPolicyEngine::new([0u8; 32]).unwrap_or_else(|e| panic!("cedar: {e}"));
    let base_ctx = PolicyContext {
        session_id: SessionId([1u8; 16]),
        autonomy_mode: AutonomyMode::Manual,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Plan,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: srx_proto::TrustRank::OperatorSigned,
        action_risk: ActionRisk::ReadOnly,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: "local".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    };
    let huge_expr = "a".repeat(MAX_DAP_EVAL_BYTES + 1);
    assert!(evaluate_dap_expression_policy(&huge_expr, true, &engine, &base_ctx, 1).is_err());
    assert!(evaluate_dap_expression_policy("x\u{202E}y", true, &engine, &base_ctx, 1).is_err());

    // 4. build_confined_adapter_plan rejects > MAX_ADAPTER_ARGS and BiDi/NUL args.
    let dir = temp_dir("deep-args");
    let adapter = dir.join("lldb-dap");
    fs::write(&adapter, b"bin").unwrap_or_else(|e| panic!("write adapter: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&adapter, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod: {e}"));
    }
    let al = AdapterAllowlist::default_allowlist();
    let too_many_args: Vec<String> = (0..=MAX_ADAPTER_ARGS).map(|i| format!("a{i}")).collect();
    assert!(
        build_confined_adapter_plan(
            &dir,
            &adapter,
            &too_many_args,
            SandboxTier::Tier2OsSandbox,
            EgressTier::AirgapLocal,
            &al,
        )
        .is_err()
    );
    assert!(
        build_confined_adapter_plan(
            &dir,
            &adapter,
            &["bad\u{202E}arg".to_owned()],
            SandboxTier::Tier2OsSandbox,
            EgressTier::AirgapLocal,
            &al,
        )
        .is_err()
    );

    // 5. DAP rejects Content-Length: +10 and invalid header names.
    for bad_hdr in [
        b"Content-Length: +10\r\n\r\n{}".as_slice(),
        b"Bad Name: 1\r\nContent-Length: 2\r\n\r\n{}".as_slice(),
    ] {
        assert!(decode_dap_frame(bad_hdr).is_err());
        let mut r = Cursor::new(bad_hdr);
        assert!(read_dap_frame_from_reader(&mut r).is_err());
    }

    // 6. Store blocks sensitive/BiDi paths, strips escapes from top_frames, caps hypotheses.
    let ws = dir.join("ws");
    let cas = dir.join("cas");
    fs::create_dir_all(ws.join(".git")).unwrap_or_else(|e| panic!("mkdir .git: {e}"));
    fs::create_dir_all(ws.join(".srx")).unwrap_or_else(|e| panic!("mkdir .srx: {e}"));
    fs::create_dir_all(ws.join(".ssh")).unwrap_or_else(|e| panic!("mkdir .ssh: {e}"));
    fs::write(ws.join(".env"), b"SECRET=1").unwrap_or_else(|e| panic!("write .env: {e}"));
    fs::write(ws.join(".git/config"), b"[core]").unwrap_or_else(|e| panic!("write git: {e}"));
    fs::write(ws.join(".srx/config.toml"), b"").unwrap_or_else(|e| panic!("write srx: {e}"));
    fs::write(ws.join(".ssh/id_ed25519"), b"k").unwrap_or_else(|e| panic!("write ssh: {e}"));

    let db_path = dir.join("srx-kernel.db");
    let store = Arc::new(KernelStore::open(&db_path).unwrap_or_else(|e| panic!("db: {e}")));
    let ctrl = StoredDebugController::new(store, ws, cas).unwrap_or_else(|e| panic!("ctrl: {e}"));
    for bad_rel in [
        ".env",
        ".git/config",
        ".srx/config.toml",
        ".ssh/id_ed25519",
        "src/a\u{202E}.rs",
    ] {
        assert!(
            matches!(
                ctrl.confine_workspace_file(bad_rel),
                Err(DebugError::WorkspaceEscape(_))
            ),
            "expected WorkspaceEscape for {bad_rel:?}"
        );
    }

    let cap = ctrl
        .capture_collapsed_stacks_profile("main;evil\x1b[31m\u{202E}leaf 42\n", 100, 0, 1)
        .unwrap_or_else(|e| panic!("capture: {e}"));
    assert!(!cap.top_frames[0].contains('\x1b'));
    assert!(!cap.top_frames[0].contains('\u{202E}'));

    let too_many_hyp: Vec<DebugHypothesis> = (0..=MAX_HYPOTHESES_PER_BATCH)
        .map(|i| DebugHypothesis {
            id: format!("h-{i}"),
            summary: "ok".to_owned(),
            state: HypothesisState::Proposed,
            probe_ids: Vec::new(),
            evidence_count: 0,
        })
        .collect();
    assert!(block_on(ctrl.register_hypotheses(SessionId([2u8; 16]), too_many_hyp)).is_err());

    #[cfg(unix)]
    {
        let sym_parent = dir.join("sym-parent");
        std::os::unix::fs::symlink(&dir, &sym_parent).unwrap_or_else(|e| panic!("sym: {e}"));
        assert!(al.validate(&sym_parent.join("lldb-dap")).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}
