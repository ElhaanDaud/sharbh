use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_mcp::McpAppManifest;
use srx_proto::{ContentDigest, SessionId, Sha256Digest};
use srx_tui::{
    ApprovalDecisionOption, ApprovalModal, ComposerCycleMode, DiffReviewController, DiffScopeMode,
    SubmitAction, TuiApp, TuiPane, render_app, smoke_render_summary,
};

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
fn renders_all_five_panes_and_scrubs_secrets() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = match Terminal::new(backend) {
        Ok(t) => t,
        Err(e) => match e {},
    };
    let mut app = TuiApp::new();
    app.chat_lines
        .push("leak sk-proj-secret1234567890".to_owned());
    app.mcp_app = Some(McpAppManifest {
        uri: "ui://summary".to_owned(),
        title: "Build Summary".to_owned(),
        tui_fallback: "Rows: 3 passed, 0 failed".to_owned(),
        schema_digest: ContentDigest([1u8; 32]),
    });

    match terminal.draw(|f| render_app(f, &app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let screen = buffer_text(&terminal);

    for pane in TuiPane::ALL {
        assert!(
            screen.contains(pane.title()),
            "missing pane {}",
            pane.title()
        );
    }
    assert!(screen.contains("Build Summary"));
    assert!(screen.contains("Rows: 3 passed, 0 failed"));
    assert!(screen.contains("[REDACTED:SRX]"));
    assert!(!screen.contains("sk-proj-secret1234567890"));
    assert!(smoke_render_summary().is_ok());
}

#[test]
fn composer_cycles_safely_and_supports_queue_steer_cancel() {
    let mut app = TuiApp::new();
    assert_eq!(app.composer.mode, ComposerCycleMode::PairXp);
    app.composer.shift_tab();
    assert_eq!(app.composer.mode, ComposerCycleMode::PlanOnly);
    app.composer.shift_tab();
    assert_eq!(app.composer.mode, ComposerCycleMode::Manual);
    app.composer.shift_tab();
    assert_eq!(app.composer.mode, ComposerCycleMode::PairXp);

    app.composer.buffer = "run tests".to_owned();
    assert_eq!(
        app.composer.submit_queue(),
        Some(SubmitAction::Queue("run tests".to_owned()))
    );
    app.composer.buffer = "stop now".to_owned();
    assert_eq!(
        app.composer.submit_steer(),
        Some(SubmitAction::Steer("stop now".to_owned()))
    );
    assert_eq!(app.composer.tap_escape(), None);
    assert_eq!(app.composer.tap_escape(), Some(SubmitAction::CancelTurn));
}

#[test]
fn approval_modal_and_undo_toast_work_cleanly() {
    let mut app = TuiApp::new();
    let card = srx_proto::ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "sharbh-0c".to_owned(),
        agent_label: "srx-agent".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["baseline".to_owned()],
        scope_summary: "Write file".to_owned(),
        command_preview: "write src/lib.rs".to_owned(),
        diff_hunks: vec!["+pub fn ok() {}".to_owned()],
        impacted_file_count: 1,
        impacted_symbol_count: 2,
        top_impacted_paths: vec!["src/lib.rs".to_owned()],
        action_risk: 2,
        reversible: true,
        tainted: false,
        session_scope_eligible: true,
        prompt_options: Vec::new(),
        arming_deadzone_ms: 0,
        expires_ns: 1000,
    };
    let mut modal = ApprovalModal::new(card);
    assert_eq!(modal.confirm(), ApprovalDecisionOption::Deny);
    modal.select_next();
    assert_eq!(modal.confirm(), ApprovalDecisionOption::AskQuestion);

    app.diff_review
        .set_scope(DiffScopeMode::CumulativeUnreviewed);
    app.diff_review.hunks.push("@@ -1 +1 @@".to_owned());
    let toast = app
        .diff_review
        .reject_all()
        .unwrap_or_else(|e| panic!("reject_all: {e}"));
    assert!(app.diff_review.hunks.is_empty());
    let backend = TestBackend::new(120, 40);
    let mut terminal = match Terminal::new(backend) {
        Ok(t) => t,
        Err(e) => match e {},
    };
    match terminal.draw(|f| render_app(f, &app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let base_screen = buffer_text(&terminal);
    assert!(base_screen.contains("UndoToast"));

    app.approval_modal = Some(modal);
    match terminal.draw(|f| render_app(f, &app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let modal_screen = buffer_text(&terminal);
    assert!(modal_screen.contains("Approval Required"));

    app.diff_review
        .restore_toast(toast.toast_id)
        .unwrap_or_else(|e| panic!("restore_toast: {e}"));
    assert_eq!(app.diff_review.hunks.len(), 1);
}
