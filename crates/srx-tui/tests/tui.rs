use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use srx_icons::IconMode;
use srx_icons::theme::{AnsiColor, OutputCapability, Rgba8, ThemeId};
use srx_mcp::McpAppManifest;
use srx_proto::{ContentDigest, SessionId, Sha256Digest};
use srx_tui::{
    ApprovalDecisionOption, ApprovalModal, ComposerCycleMode, DiffReviewController, DiffScopeMode,
    SubmitAction, TuiApp, TuiPane, ansi_to_ratatui, render_app, smoke_render_summary,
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

fn find_line_start_fg(terminal: &Terminal<TestBackend>, needle: &str) -> Option<Color> {
    let buf = terminal.backend().buffer();
    for y in 0..buf.area.height {
        let mut row = String::new();
        for x in 0..buf.area.width {
            row.push_str(buf[(x, y)].symbol());
        }
        if let Some(byte_idx) = row.find(needle) {
            let col = row[..byte_idx].chars().count() as u16;
            if col < buf.area.width {
                return Some(buf[(col, y)].fg);
            }
        }
    }
    None
}

#[test]
fn ver_surf_65_66_tui_themes_safety_capsule_and_no_color_snapshots() {
    assert_eq!(ansi_to_ratatui(AnsiColor::Reset), Color::Reset);
    assert_eq!(ansi_to_ratatui(AnsiColor::Index16(3)), Color::Indexed(3));
    assert_eq!(
        ansi_to_ratatui(AnsiColor::Index256(196)),
        Color::Indexed(196)
    );
    assert_eq!(
        ansi_to_ratatui(AnsiColor::TrueColor(Rgba8::rgb(12, 34, 56))),
        Color::Rgb(12, 34, 56)
    );

    let all_themes = [
        ThemeId::Dark,
        ThemeId::Light,
        ThemeId::HcDark,
        ThemeId::HcLight,
        ThemeId::Parchment,
        ThemeId::Twilight,
        ThemeId::Oled,
    ];
    let backend = TestBackend::new(120, 40);
    let mut terminal = match Terminal::new(backend) {
        Ok(t) => t,
        Err(e) => match e {},
    };

    for theme_id in all_themes {
        for cvd_safe in [false, true] {
            let mut app = TuiApp::new();
            app.set_theme(theme_id.slug(), Some(cvd_safe));
            match terminal.draw(|f| render_app(f, &app)) {
                Ok(_) => {}
                Err(e) => match e {},
            }
            let screen = buffer_text(&terminal);
            let expected_label = if cvd_safe {
                format!("Theme: {}+cvd", theme_id.slug())
            } else {
                format!("Theme: {}", theme_id.slug())
            };
            assert!(
                screen.contains(&expected_label),
                "missing header theme label `{expected_label}`"
            );
        }
    }

    let critical_card = srx_proto::ApprovalCard {
        request_id: [9u8; 16],
        session_id: SessionId([8u8; 16]),
        worktree_label: "sharbh-0c".to_owned(),
        agent_label: "srx-agent".to_owned(),
        action_digest: ContentDigest([7u8; 32]),
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["safety-capsule".to_owned()],
        scope_summary: "Delete table".to_owned(),
        command_preview: "drop table users".to_owned(),
        diff_hunks: vec!["-users".to_owned()],
        impacted_file_count: 1,
        impacted_symbol_count: 1,
        top_impacted_paths: vec!["db/schema.sql".to_owned()],
        action_risk: 3,
        reversible: false,
        tainted: true,
        session_scope_eligible: false,
        prompt_options: Vec::new(),
        arming_deadzone_ms: 0,
        expires_ns: 1000,
    };

    // NoColor + AsciiOnly preserves diff gutters with zero colors when modal is closed.
    let mut no_color_app = TuiApp::new();
    no_color_app.output_cap = OutputCapability::NoColor;
    no_color_app.icon_mode = IconMode::AsciiOnly;
    no_color_app.diff_review.hunks = vec![
        "@@ -1 +1 @@".to_owned(),
        "+added".to_owned(),
        "-removed".to_owned(),
    ];

    match terminal.draw(|f| render_app(f, &no_color_app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let no_color_diff_screen = buffer_text(&terminal);
    assert!(no_color_diff_screen.contains("@@ -1 +1 @@"));
    assert!(no_color_diff_screen.contains("+added"));
    assert!(no_color_diff_screen.contains("-removed"));
    let buf = terminal.backend().buffer();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let cell = &buf[(x, y)];
            assert_eq!(cell.fg, Color::Reset, "non-reset diff fg at ({x}, {y})");
            assert_eq!(cell.bg, Color::Reset, "non-reset diff bg at ({x}, {y})");
        }
    }

    // NoColor + AsciiOnly preserves Safety Capsule markers with zero colors when modal is open.
    no_color_app.approval_modal = Some(ApprovalModal::new(critical_card));
    match terminal.draw(|f| render_app(f, &no_color_app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let no_color_modal_screen = buffer_text(&terminal);
    assert!(no_color_modal_screen.contains("[NON-REVERSIBLE] NR"));
    assert!(no_color_modal_screen.contains("[TAINTED] TN"));
    let buf = terminal.backend().buffer();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let cell = &buf[(x, y)];
            assert_eq!(cell.fg, Color::Reset, "non-reset modal fg at ({x}, {y})");
            assert_eq!(cell.bg, Color::Reset, "non-reset modal bg at ({x}, {y})");
        }
    }

    // TrueColor projects exact diff.add_fg and diff.del_fg values onto +added and -removed.
    let mut tc_app = TuiApp::new();
    tc_app.set_theme("dark", Some(true));
    tc_app.output_cap = OutputCapability::TrueColor;
    tc_app.diff_review.hunks = vec![
        "@@ -1 +1 @@".to_owned(),
        "+added".to_owned(),
        "-removed".to_owned(),
    ];
    match terminal.draw(|f| render_app(f, &tc_app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let add_fg = tc_app.theme.spec.diff.add_fg;
    let del_fg = tc_app.theme.spec.diff.del_fg;
    assert_eq!(
        find_line_start_fg(&terminal, "+added"),
        Some(Color::Rgb(add_fg.r, add_fg.g, add_fg.b))
    );
    assert_eq!(
        find_line_start_fg(&terminal, "-removed"),
        Some(Color::Rgb(del_fg.r, del_fg.g, del_fg.b))
    );

    // Preset and deprecated alias checks.
    let mut alias_app = TuiApp::new();
    alias_app.set_theme("cvd-safe", None);
    assert!(alias_app.theme.selection.cvd_safe);
    alias_app.set_theme("high-contrast-dark", Some(false));
    assert_eq!(alias_app.theme.selection.id, ThemeId::HcDark);
    assert!(alias_app.theme.deprecated_alias);
}

#[test]
fn context_overlay_scrubs_secrets_and_modal_fails_closed() {
    let mut app = TuiApp::new();
    app.context_overlay.visible = true;
    app.context_overlay.segments.push(srx_tui::ContextSegment {
        kind: srx_tui::ContextSegmentKind::Memory,
        label: "memo sk-proj-supersecret123456".to_owned(),
        bytes: 32,
        tokens: 8,
    });
    let backend = TestBackend::new(120, 40);
    let mut terminal = match Terminal::new(backend) {
        Ok(t) => t,
        Err(e) => match e {},
    };
    match terminal.draw(|f| render_app(f, &app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let screen = buffer_text(&terminal);
    assert!(screen.contains("[REDACTED:SRX]"));
    assert!(!screen.contains("sk-proj-supersecret123456"));

    let card = srx_proto::ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "wt".to_owned(),
        agent_label: "srx-agent".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec![],
        scope_summary: "op".to_owned(),
        command_preview: "cmd".to_owned(),
        diff_hunks: vec![],
        impacted_file_count: 0,
        impacted_symbol_count: 0,
        top_impacted_paths: vec![],
        action_risk: 1,
        reversible: true,
        tainted: false,
        session_scope_eligible: false,
        prompt_options: vec![],
        arming_deadzone_ms: 0,
        expires_ns: 0,
    };
    let mut modal = ApprovalModal::new(card);
    modal.selected_index = 99;
    assert_eq!(modal.confirm(), ApprovalDecisionOption::Deny);
}
