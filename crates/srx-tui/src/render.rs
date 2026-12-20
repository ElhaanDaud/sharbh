//! Ratatui rendering for all 5 panes, approval modal, undo toast, and smoke render.

use crate::{ApprovalDecisionOption, TuiApp, TuiError, TuiPane};
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Sparkline, Wrap};

/// Renders the full `srx-tui` layout into `frame`.
pub fn render_app(frame: &mut Frame<'_>, app: &TuiApp) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(area);

    render_header(frame, vertical[0], app);

    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(22),
            Constraint::Percentage(46),
            Constraint::Percentage(32),
        ])
        .split(vertical[1]);

    render_sessions(frame, middle[0], app);
    render_chat(frame, middle[1], app);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(middle[2]);

    render_dag(frame, right[0], app);
    render_diff(frame, right[1], app);
    render_mcp_app(frame, right[2], app);
    render_footer(frame, vertical[2], app);

    if let Some(modal) = &app.approval_modal {
        render_approval_modal(frame, area, app, modal);
    } else if app.context_overlay.visible {
        render_context_overlay(frame, area, app);
    }
}

fn pane_block(pane: TuiPane, active: TuiPane) -> Block<'static> {
    let style = if pane == active {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    Block::default()
        .title(pane.title())
        .borders(Borders::ALL)
        .border_style(style)
}

fn render_header(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(24)])
        .split(area);

    let status = format!(
        "Sharbh TUI | Mode: {} | Active: {}",
        app.composer.mode.label(),
        app.active_pane.title()
    );
    let bar = Paragraph::new(status).block(Block::default().borders(Borders::ALL));
    frame.render_widget(bar, cols[0]);

    if let Some(sp) = &app.sparkline {
        let spark = Sparkline::default()
            .block(Block::default().title("RSS MB").borders(Borders::ALL))
            .data(&sp.samples)
            .style(Style::default().fg(Color::Green));
        frame.render_widget(spark, cols[1]);
    }
}

fn render_sessions(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let lines: Vec<Line<'_>> = app
        .sessions
        .iter()
        .map(|s| Line::from(app.scrub_text(s)))
        .collect();
    let widget = Paragraph::new(lines)
        .block(pane_block(TuiPane::Sessions, app.active_pane))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

fn render_chat(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let lines: Vec<Line<'_>> = app
        .chat_lines
        .iter()
        .map(|s| Line::from(app.scrub_text(s)))
        .collect();
    let widget = Paragraph::new(lines)
        .block(pane_block(TuiPane::ChatPty, app.active_pane))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

fn render_dag(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let lines: Vec<Line<'_>> = app
        .dag_lines
        .iter()
        .map(|s| Line::from(app.scrub_text(s)))
        .collect();
    let widget = Paragraph::new(lines)
        .block(pane_block(TuiPane::DagPlan, app.active_pane))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

fn render_diff(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let mut lines: Vec<Line<'_>> = Vec::new();
    lines.push(Line::from(format!("Scope: {:?}", app.diff_review.scope)));
    if app.diff_review.hunks.is_empty() {
        lines.push(Line::from("No pending hunks."));
    } else {
        for h in &app.diff_review.hunks {
            lines.push(Line::from(app.scrub_text(h)));
        }
    }
    if let Some(toast) = &app.diff_review.active_toast {
        lines.push(Line::from(Span::styled(
            format!("UndoToast ({} ms): press u to restore", toast.ttl_ms),
            Style::default().fg(Color::Yellow),
        )));
    }
    let widget = Paragraph::new(lines)
        .block(pane_block(TuiPane::DiffReview, app.active_pane))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

fn render_mcp_app(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let lines = match &app.mcp_app {
        Some(manifest) => vec![
            Line::from(format!("Title: {}", app.scrub_text(&manifest.title))),
            Line::from(format!("URI: {}", app.scrub_text(&manifest.uri))),
            Line::from(app.scrub_text(&manifest.tui_fallback)),
        ],
        None => vec![Line::from("No active ui:// app.")],
    };
    let widget = Paragraph::new(lines)
        .block(pane_block(TuiPane::McpApp, app.active_pane))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}

fn render_footer(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let text = format!(
        "Prompt> {}  [Enter=Queue Alt+Enter=Steer Shift+Tab=Mode Esc-Esc=Cancel]",
        app.scrub_text(&app.composer.buffer)
    );
    let widget = Paragraph::new(text).block(Block::default().borders(Borders::ALL));
    frame.render_widget(widget, area);
}

fn render_approval_modal(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &TuiApp,
    modal: &crate::ApprovalModal,
) {
    let popup = centered_rect(64, 48, area);
    frame.render_widget(Clear, popup);

    let mut lines = vec![
        Line::from(format!(
            "Action: {}",
            app.scrub_text(&modal.card.scope_summary)
        )),
        Line::from(format!(
            "Command: {}",
            app.scrub_text(&modal.card.command_preview)
        )),
        Line::from(format!(
            "Impact: {} files, {} symbols",
            modal.card.impacted_file_count, modal.card.impacted_symbol_count
        )),
        Line::from(""),
    ];

    for (idx, opt) in ApprovalDecisionOption::ALL.iter().enumerate() {
        let marker = if idx == modal.selected_index {
            ">"
        } else {
            " "
        };
        lines.push(Line::from(format!("{marker} {}", opt.label())));
    }

    let block = Block::default()
        .title("Approval Required")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let widget = Paragraph::new(lines).block(block).wrap(Wrap { trim: true });
    frame.render_widget(widget, popup);
}

fn render_context_overlay(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let popup = centered_rect(56, 40, area);
    frame.render_widget(Clear, popup);
    let mut lines = vec![Line::from(format!(
        "Total tokens: {}",
        app.context_overlay.total_tokens()
    ))];
    for seg in &app.context_overlay.segments {
        lines.push(Line::from(format!(
            "{:?} {}: {} tok ({} B)",
            seg.kind, seg.label, seg.tokens, seg.bytes
        )));
    }
    let widget = Paragraph::new(lines).block(
        Block::default()
            .title("/context Audit")
            .borders(Borders::ALL),
    );
    frame.render_widget(widget, popup);
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(v[1])[1]
}

/// Renders one headless `120x40` frame via [`TestBackend`] and returns a summary line.
pub fn smoke_render_summary() -> Result<String, TuiError> {
    let backend = TestBackend::new(120, 40);
    let mut terminal = match Terminal::new(backend) {
        Ok(t) => t,
        Err(e) => match e {},
    };
    let app = TuiApp::new();
    match terminal.draw(|f| render_app(f, &app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    Ok("srx-tui smoke render OK: 120x40, 5 panes, mode=PairXp".to_owned())
}
