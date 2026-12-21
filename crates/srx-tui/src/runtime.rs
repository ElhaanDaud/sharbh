//! Interactive crossterm/Ratatui terminal event loop used by the unified `srx` binary.

use crate::app::{LayoutMode, SubmitAction, TuiApp};
use crate::daemon::DaemonBridge;
use crate::render::render_app;
use crate::theme::detect_runtime_theme;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use srx_kernel::PathRedactionContext;
use std::env;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Options passed from the unified `srx` binary into the interactive TUI loop.
#[derive(Debug, Clone, Default)]
pub struct TuiRunOptions {
    pub mini: bool,
    pub theme: Option<String>,
    pub cvd_safe: Option<bool>,
    pub ascii_icons: bool,
    pub state_dir: Option<PathBuf>,
}

struct RawTerminalGuard;

impl Drop for RawTerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
    }
}

/// Runs the interactive full-screen Ratatui session on the attached terminal.
pub fn run_interactive(opts: &TuiRunOptions) -> io::Result<()> {
    let (resolved, output_cap, icon_mode) =
        detect_runtime_theme(opts.theme.as_deref(), opts.cvd_safe, opts.ascii_icons);
    enable_raw_mode()?;
    let _guard = RawTerminalGuard;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let layout_mode = if opts.mini {
        LayoutMode::Mini
    } else {
        LayoutMode::Full
    };
    let mut app = TuiApp::new()
        .with_theme(resolved, output_cap, icon_mode)
        .with_layout_mode(layout_mode);

    let default_ctx = PathRedactionContext {
        repo_root: env::current_dir()
            .ok()
            .map(|p| p.to_string_lossy().into_owned()),
        home_dir: env::var("HOME").ok().filter(|s| !s.is_empty()),
    };

    let mut bridge = opts.state_dir.clone().map(DaemonBridge::new);
    if let Some(b) = bridge.as_mut() {
        let _ = b.sync_into(&mut app);
    }
    let mut last_sync = Instant::now();

    loop {
        if let Some(b) = bridge.as_mut()
            && last_sync.elapsed() >= Duration::from_secs(2)
        {
            let _ = b.sync_into(&mut app);
            last_sync = Instant::now();
        }
        terminal.draw(|f| render_app(f, &app))?;
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
        {
            if app.leader_hud.active {
                match key.code {
                    KeyCode::Esc => app.cancel_leader(),
                    KeyCode::Char(c) => {
                        let _ = app.handle_leader_key(c, default_ctx.clone());
                    }
                    _ => app.cancel_leader(),
                }
                continue;
            }
            match (key.code, key.modifiers) {
                (KeyCode::Char('q'), KeyModifiers::CONTROL) => break,
                (KeyCode::Char('k'), KeyModifiers::CONTROL) => app.open_leader(),
                (KeyCode::Tab, KeyModifiers::NONE) => {
                    app.active_pane = app.active_pane.next();
                }
                (KeyCode::BackTab, _) => app.composer.shift_tab(),
                (KeyCode::Enter, KeyModifiers::ALT) => {
                    let _ = app.composer.submit_steer();
                }
                (KeyCode::Enter, _) => {
                    if let Some(SubmitAction::Queue(text)) = app.composer.submit_queue()
                        && text.starts_with('/')
                    {
                        let cmd = text.split_whitespace().next().unwrap_or("");
                        if matches!(
                            cmd,
                            "/workers" | "/worker-status" | "/verify-self-test" | "/relay-probe"
                        ) {
                            if let Some(b) = bridge.as_ref() {
                                if let Err(e) = b.dispatch_worker_slash(&mut app, &text) {
                                    app.push_chat_line(&format!("[srxd] {e}"));
                                }
                            } else {
                                app.push_chat_line(
                                    "[srxd] standalone mode (no --state-dir configured)",
                                );
                            }
                        } else if matches!(cmd, "/plan-create" | "/plan-status" | "/plan-dep") {
                            if let Some(b) = bridge.as_ref() {
                                if let Err(e) = b.dispatch_plan_slash(&mut app, &text) {
                                    app.push_chat_line(&format!("[srxd] {e}"));
                                }
                            } else {
                                app.push_chat_line(
                                    "[srxd] standalone mode (no --state-dir configured)",
                                );
                            }
                        } else {
                            let _ = app.handle_slash_command(&text, default_ctx.clone());
                        }
                    }
                }
                (KeyCode::Esc, _) => {
                    if app.approval_modal.is_none() && app.report_modal.is_some() {
                        app.close_report_composer();
                    } else if app.approval_modal.is_none() {
                        let _ = app.composer.tap_escape();
                    }
                }
                (KeyCode::Backspace, _) => {
                    app.composer.buffer.pop();
                }
                (KeyCode::Char(c), _) => {
                    app.composer.buffer.push(c);
                }
                _ => {}
            }
        }
    }
    Ok(())
}
