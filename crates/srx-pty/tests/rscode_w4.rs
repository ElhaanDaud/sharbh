use srx_proto::ReconnectSecret;
use srx_pty::{
    AttachSessionRequest, MAX_OUTPUT_CHANNEL_LINES, OutputChannelKind, OutputChannelRegistry,
    OutputLogLevel, ProcessEntry, ProcessExplorerModel, ProcessRole, ProcessSortKey, PtyError,
    PtyGroupState, SessionId, WorkspaceGroupId,
};

#[test]
fn output_channels_scrub_secrets_strip_bidi_and_cap_lines() {
    let mut reg = OutputChannelRegistry::new();
    let line = reg
        .append(
            "build",
            OutputChannelKind::Build,
            OutputLogLevel::Info,
            "ok \u{202E}done\r\n",
        )
        .unwrap_or_else(|e| panic!("append: {e}"));
    assert_eq!(line.text, "ok done");
    assert!(!line.redacted);

    let secret = reg
        .append(
            "build",
            OutputChannelKind::Build,
            OutputLogLevel::Error,
            "OPENAI_API_KEY=sk-proj-1234567890abcdef1234567890abcdef",
        )
        .unwrap_or_else(|e| panic!("append secret: {e}"));
    assert!(secret.redacted);
    assert!(!secret.text.contains("sk-proj-"));

    let chan = reg
        .get_mut("build")
        .unwrap_or_else(|| panic!("missing chan"));
    assert_eq!(chan.filter(OutputLogLevel::Error, "").len(), 1);
    for i in 0..(MAX_OUTPUT_CHANNEL_LINES + 10) {
        chan.append(OutputLogLevel::Trace, &format!("line {i}"));
    }
    assert_eq!(chan.len(), MAX_OUTPUT_CHANNEL_LINES);
    assert!(chan.dropped_lines() >= 10);
    assert_eq!(chan.tail(2).len(), 2);
}

#[test]
fn process_explorer_merges_pty_sessions_sorts_and_protects_daemon() {
    let secret = ReconnectSecret::from_bytes([0x22; 32]);
    let mut group = PtyGroupState::new(WorkspaceGroupId([1u8; 16]), "pty.sock", secret);
    let sid = SessionId([9u8; 16]);
    group
        .attach_session(AttachSessionRequest {
            session_id: sid,
            cols: 80,
            rows: 24,
        })
        .unwrap_or_else(|e| panic!("attach: {e}"));

    let mut explorer = ProcessExplorerModel::new();
    explorer
        .register(ProcessEntry {
            pid: 100,
            label: "srxd".to_owned(),
            role: ProcessRole::Daemon,
            session_id: None,
            rss_bytes: 50_000,
            cpu_bps: 120,
            owned_by_workspace: false,
        })
        .unwrap_or_else(|e| panic!("reg daemon: {e}"));
    explorer
        .register(ProcessEntry {
            pid: 200,
            label: "rust-analyzer".to_owned(),
            role: ProcessRole::Lsp,
            session_id: None,
            rss_bytes: 180_000,
            cpu_bps: 500,
            owned_by_workspace: true,
        })
        .unwrap_or_else(|e| panic!("reg lsp: {e}"));

    let by_rss = explorer.snapshot(Some(&group), ProcessSortKey::RssDesc);
    assert_eq!(by_rss.len(), 3);
    assert_eq!(by_rss[0].pid, 200);

    let by_pid = explorer.snapshot(Some(&group), ProcessSortKey::PidAsc);
    assert_eq!(by_pid[0].pid, 100);

    assert!(matches!(
        explorer.validate_kill_request(100),
        Err(PtyError::ObserverReadOnly)
    ));
    let ok_kill = explorer
        .validate_kill_request(200)
        .unwrap_or_else(|e| panic!("kill ok: {e}"));
    assert_eq!(ok_kill.pid, 200);
}
