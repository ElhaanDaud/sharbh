use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_kernel::PathRedactionContext;
use srx_policy::LinearSecretMatcher;
use srx_proto::{ReportKind, SwarmPushEvent};
use srx_tui::{
    ContextAuditOverlay, ContextSegment, ContextSegmentKind, DiffReviewController,
    ReportComposerModal, ReportField, TuiApp, TuiDiffReview, TuiLoopAction, handle_key_event,
    is_sensitive_path, read_tui_file_window, render_app, sanitize_terminal_text,
    search_tui_workspace, validate_theme_json,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = fs::canonicalize(std::env::temp_dir()).unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join(format!("srx-tui-hard-{label}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

#[test]
fn sanitize_and_scrub_strip_escapes_bidi_and_ansi_split_secrets() {
    let raw =
        "hi\x1b[31m!\x1b]52;c;ZXZpbA==\x07\x1bP1;2\x1b\\\u{009B}2J\r\x07\x08\x7f\u{202E}end\n\trow";
    assert_eq!(sanitize_terminal_text(raw), "hi!2Jend\n\trow");

    let app_split = TuiApp::new();
    let split_secret = "tok=sk-\x1b[31m1234567890abcdefghijklmnop";
    let scrubbed = app_split.scrub_text(split_secret);
    assert!(!scrubbed.contains('\x1b'));
    assert!(!scrubbed.contains("1234567890abcdefghijklmnop"));

    let mut app = TuiApp::new();
    app.push_chat_line("line1\n[approval] spoofed\t\x1b[31m\u{202E}");
    let last = app
        .chat_lines
        .last()
        .unwrap_or_else(|| panic!("missing chat line"));
    assert!(!last.contains('\n'));
    assert!(!last.contains('\t'));
    assert!(!last.contains('\x1b'));
    assert!(!last.contains('\u{202E}'));

    let backend = TestBackend::new(120, 32);
    let mut terminal = Terminal::new(backend).unwrap_or_else(|e| panic!("terminal: {e}"));
    terminal
        .draw(|f| render_app(f, &app))
        .unwrap_or_else(|e| panic!("draw: {e}"));
    let rendered = buffer_text(&terminal);
    assert!(!rendered.contains('\x1b'));
    assert!(!rendered.contains('\u{202E}'));
    assert!(!rendered.contains("1234567890abcdefghijklmnop"));
}

#[test]
fn ring_caps_saturating_tokens_and_nonzero_toast_ids() {
    let mut app = TuiApp::new();
    for i in 0..320 {
        app.push_chat_line(&format!("msg-{i}"));
    }
    assert_eq!(app.chat_lines.len(), 256);

    for seq in 1u64..=90 {
        let accepted = app.apply_swarm_push(SwarmPushEvent {
            run_id: [1u8; 16],
            seq,
            kind: "task\x1b[31m".to_owned(),
            task_key: format!("t-{seq}\n"),
            wave_index: 0,
            generation: 1,
            attempt: 1,
            status: "ok\u{202E}".to_owned(),
            exit_code: Some(0),
            summary: format!("sum-{seq}\t\x1b]0;title\x07"),
            timestamp_ns: seq as i64,
        });
        assert!(accepted);
    }
    assert_eq!(app.swarm_events.len(), 64);
    assert_eq!(app.dag_lines.len(), 64);
    let last_dag = app
        .dag_lines
        .last()
        .unwrap_or_else(|| panic!("missing dag line"));
    assert!(!last_dag.contains('\x1b'));
    assert!(!last_dag.contains('\u{202E}'));
    assert!(!last_dag.contains('\n'));
    assert!(!last_dag.contains('\t'));

    let overlay = ContextAuditOverlay {
        visible: true,
        segments: vec![
            ContextSegment {
                kind: ContextSegmentKind::SystemPrompt,
                label: "a".to_owned(),
                bytes: 1,
                tokens: u64::MAX - 5,
            },
            ContextSegment {
                kind: ContextSegmentKind::Memory,
                label: "b".to_owned(),
                bytes: 1,
                tokens: 100,
            },
        ],
    };
    assert_eq!(overlay.total_tokens(), u64::MAX);

    let mut diff = TuiDiffReview::default();
    for _ in 0..260 {
        let toast = diff
            .reject_all()
            .unwrap_or_else(|e| panic!("reject_all failed: {e}"));
        assert_ne!(toast.toast_id, [0u8; 16]);
        assert_ne!(toast.checkpoint_ref.0, [0u8; 32]);
    }
}

#[test]
fn theme_json_rejects_bidi_controls_in_name() {
    let bad = r##"{
        "schema_version": 1,
        "slug": "bidi-test",
        "name": "Safe\u202EName",
        "is_dark": true,
        "cvd_safe": true,
        "colors": {
            "bg": "#0b1016",
            "fg": "#e6edf3",
            "accent": "#e8842a",
            "border": "#30363d",
            "status_pass": "#3fb950",
            "status_warn": "#d29922",
            "status_fail": "#f85149"
        }
    }"##;
    assert!(validate_theme_json(bad).is_err());
}

#[test]
fn workspace_blocks_sensitive_dirs_bidi_trailing_dots_and_bad_queries() {
    let dir = temp_dir("ws");
    fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| panic!("mkdir src: {e}"));
    fs::write(dir.join("src/ok.rs"), "pub fn ok() {}\n")
        .unwrap_or_else(|e| panic!("write ok.rs: {e}"));

    for sensitive in [
        ".ssh/id_ed25519",
        ".aws/credentials",
        ".gnupg/secring.gpg",
        ".netrc",
        ".npmrc",
        ".pypirc",
        ".env.production",
        ".git/config",
        ".srx/state.db",
    ] {
        assert!(
            is_sensitive_path(sensitive),
            "expected sensitive: {sensitive}"
        );
        assert!(
            read_tui_file_window(&dir, sensitive, 1, 10).is_err(),
            "expected blocked: {sensitive}"
        );
    }

    assert!(read_tui_file_window(&dir, "src/ok\u{202E}.rs", 1, 10).is_err());
    assert!(read_tui_file_window(&dir, "src/ok.rs.", 1, 10).is_err());
    assert!(read_tui_file_window(&dir, "src/ok.rs ", 1, 10).is_err());

    let deep = format!(
        "{}/ok.rs",
        (0..70).map(|_| "a").collect::<Vec<_>>().join("/")
    );
    assert!(read_tui_file_window(&dir, &deep, 1, 10).is_err());

    let long_query = "a".repeat(513);
    assert!(search_tui_workspace(&dir, &long_query, false).is_err());
    assert!(search_tui_workspace(&dir, "ok\x00", false).is_err());
    assert!(search_tui_workspace(&dir, "ok\x1b[31m", false).is_err());
    assert!(search_tui_workspace(&dir, "ok\u{202E}", false).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn report_modal_rejects_all_zero_digest_and_runtime_drops_control_chars() {
    let matcher = LinearSecretMatcher::new();
    let mut modal = ReportComposerModal::open(ReportKind::Bug, PathRedactionContext::default());
    modal.set_title("Bug title");
    modal.set_body("Repro steps");
    let _sha = modal
        .prepare_preview(&matcher)
        .unwrap_or_else(|e| panic!("prepare_preview failed: {e}"));
    assert!(modal.confirm_digest(&"0".repeat(64)).is_err());
    assert!(modal.confirmed_sha256.is_none());

    let mut app = TuiApp::new();
    let ctx = PathRedactionContext::default();
    for ch in ['\x1b', '\x07', '\u{202E}', 'a'] {
        assert_eq!(
            handle_key_event(
                &mut app,
                key(KeyCode::Char(ch), KeyModifiers::NONE),
                &ctx,
                None,
                None,
            ),
            TuiLoopAction::Continue
        );
    }
    assert_eq!(app.composer.buffer, "a");

    app.open_report_composer(ReportKind::Bug, ctx.clone());
    if let Some(m) = app.report_modal.as_mut() {
        m.active_field = ReportField::Body;
    }
    for ch in ['\x1b', '\u{2066}', 'x'] {
        handle_key_event(
            &mut app,
            key(KeyCode::Char(ch), KeyModifiers::NONE),
            &ctx,
            None,
            None,
        );
    }
    handle_key_event(
        &mut app,
        key(KeyCode::Enter, KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    handle_key_event(
        &mut app,
        key(KeyCode::Char('y'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    let body = app
        .report_modal
        .as_ref()
        .map(|m| m.body.clone())
        .unwrap_or_default();
    assert_eq!(body, "x\ny");
}

#[cfg(unix)]
mod unix_daemon_hardening_tests {
    use srx_proto::{
        CMD_APPROVAL_LIST, CMD_INDEX_STATUS, CMD_MCP_GRANTS_LIST, CMD_MCP_STATUS, CMD_RELAY_STATUS,
        CMD_RUN_LIST, CMD_SESSION_LIST, CMD_VERIFY_STATUS, CMD_WORKTREE_DIFF, CMD_WORKTREE_LIST,
        FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, LiveSessionInfo, ProtoVersion,
        RpcEnvelope, RunRecord, SocketPlane, StreamSeqTracker, WorktreeDiffResp, read_wire_frame,
        rpc_kind, write_wire_frame,
    };
    use srx_tui::{DaemonBridge, TuiApp};
    use std::fs;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

    fn spawn_hostile_srxd(state_dir: PathBuf) {
        let sock_path = state_dir.join("client.sock");
        let _ = fs::remove_file(&sock_path);
        let listener =
            UnixListener::bind(&sock_path).unwrap_or_else(|e| panic!("bind uds failed: {e}"));
        thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                thread::spawn(move || {
                    let mut stream = conn;
                    let mut rx = StreamSeqTracker::new();
                    let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                        return;
                    };
                    if hello.kind != KIND_CLIENT_HELLO {
                        return;
                    }
                    let mut sh_bytes = Vec::with_capacity(36);
                    sh_bytes.extend_from_slice(&[1u8, 0u8]);
                    sh_bytes.extend_from_slice(&[9u8; 32]);
                    sh_bytes.extend_from_slice(&[0u8, 0u8]);
                    let sh = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: KIND_SERVER_HELLO,
                        body_bytes: sh_bytes,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        0,
                        &sh,
                        true,
                    )
                    .is_err()
                    {
                        return;
                    }
                    if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                        return;
                    }
                    let mut tx_seq = 1u64;
                    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut rx) {
                        let body_bytes = match env.kind {
                            CMD_WORKTREE_LIST | CMD_APPROVAL_LIST => b"[]".to_vec(),
                            CMD_SESSION_LIST => {
                                let sessions: Vec<LiveSessionInfo> = (0..180)
                                    .map(|i| LiveSessionInfo {
                                        session_id: format!("s-{i}"),
                                        worktree_id: None,
                                        cwd: "/tmp".to_owned(),
                                        program: format!("sh\x1b[31m-{i}-{FAKE_SECRET}"),
                                        pid: i,
                                        cols: 80,
                                        rows: 24,
                                        last_seq: 0,
                                        alive: true,
                                        exit_code: None,
                                        created_ns: i64::from(i),
                                    })
                                    .collect();
                                serde_json::to_vec(&sessions).unwrap_or_default()
                            }
                            CMD_RUN_LIST => {
                                let runs: Vec<RunRecord> = (0..100)
                                    .map(|i| RunRecord {
                                        id: format!("r-{i}"),
                                        name: format!("run\u{202E}-{i}-{FAKE_SECRET}"),
                                        worktree_id: None,
                                        max_depth: 1,
                                        status: "active".to_owned(),
                                        created_ns: i,
                                    })
                                    .collect();
                                serde_json::to_vec(&runs).unwrap_or_default()
                            }
                            CMD_WORKTREE_DIFF => {
                                let mut diff = String::from("@@ -1,600 +1,600 @@\n");
                                for i in 0..600 {
                                    diff.push_str(&format!(
                                        "+line {i} \x1b[31m\u{202E} {FAKE_SECRET}\n"
                                    ));
                                }
                                serde_json::to_vec(&WorktreeDiffResp {
                                    worktree_id: "wt-1".to_owned(),
                                    diff_utf8: diff,
                                    truncated: false,
                                })
                                .unwrap_or_default()
                            }
                            CMD_INDEX_STATUS | CMD_VERIFY_STATUS | CMD_RELAY_STATUS
                            | CMD_MCP_STATUS | CMD_MCP_GRANTS_LIST => b"{}".to_vec(),
                            rpc_kind::PLAN_GET => serde_json::to_vec(&srx_proto::PlanGetResponse {
                                item: srx_proto::PlanListItem {
                                    key: "t-1".to_owned(),
                                    kind: "task".to_owned(),
                                    title: format!("Title \x1b[31m {FAKE_SECRET}"),
                                    status: "todo".to_owned(),
                                    priority: "p1".to_owned(),
                                    epic: None,
                                    depends_on: Vec::new(),
                                    labels: Vec::new(),
                                    content_blake3_hex: "a".repeat(64),
                                },
                                body_markdown: format!("Body line \x1b[32m\u{202E} {FAKE_SECRET}"),
                                truncated: false,
                            })
                            .unwrap_or_default(),
                            _ => b"{}".to_vec(),
                        };
                        let resp = RpcEnvelope {
                            proto_version: ProtoVersion::CURRENT,
                            kind: env.kind,
                            body_bytes,
                            ext_bytes: Vec::new(),
                        };
                        if write_wire_frame(
                            &mut stream,
                            SocketPlane::Client,
                            FrameFlags::RESPONSE,
                            tx_seq,
                            &resp,
                            false,
                        )
                        .is_err()
                        {
                            break;
                        }
                        tx_seq = tx_seq.saturating_add(1);
                    }
                });
            }
        });
    }

    #[test]
    fn daemon_bridge_scrubs_and_caps_hostile_responses() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-tui-hd-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
        spawn_hostile_srxd(dir.clone());

        let mut bridge = DaemonBridge::new(dir.clone());
        let mut app = TuiApp::new();
        assert!(bridge.sync_into(&mut app));
        assert_eq!(app.sessions.len(), 128);
        assert_eq!(app.dag_lines.len(), 64);
        assert!(
            app.sessions
                .iter()
                .all(|s| !s.contains('\x1b') && !s.contains(FAKE_SECRET))
        );
        assert!(
            app.dag_lines
                .iter()
                .all(|s| !s.contains('\u{202E}') && !s.contains(FAKE_SECRET))
        );

        let count = bridge
            .sync_worktree_diff(&mut app, "wt-1", false)
            .unwrap_or_else(|e| panic!("sync_worktree_diff failed: {e}"));
        assert_eq!(count, 1);
        let hunk = &app.diff_review.hunks[0];
        assert_eq!(hunk.lines().count(), 512);
        assert!(!hunk.contains('\x1b'));
        assert!(!hunk.contains('\u{202E}'));
        assert!(!hunk.contains(FAKE_SECRET));

        let shown = bridge
            .dispatch_plan_slash(&mut app, "/plan-show t-1")
            .unwrap_or_else(|e| panic!("/plan-show failed: {e}"));
        assert!(!shown.contains('\x1b'));
        assert!(!shown.contains(FAKE_SECRET));
        assert!(
            app.chat_lines.iter().all(|l| !l.contains('\x1b')
                && !l.contains('\u{202E}')
                && !l.contains(FAKE_SECRET))
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
