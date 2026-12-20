#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-tui` binary supporting `--help`, `--version`, `--smoke-render`, and interactive TTY loop.

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use srx_kernel::PathRedactionContext;
use srx_tui::theme::detect_runtime_theme;
use srx_tui::{
    DaemonBridge, LayoutMode, SubmitAction, TuiApp, render_app, smoke_render_mini_summary,
    smoke_render_summary,
};
use std::env;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

struct CliOptions {
    help: bool,
    version: bool,
    smoke_render: bool,
    mini: bool,
    theme: Option<String>,
    cvd_safe: Option<bool>,
    ascii_icons: bool,
    state_dir: Option<PathBuf>,
}

fn parse_bool(raw: &str) -> Result<bool, String> {
    match raw {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(format!("invalid boolean for --cvd-safe: {other}")),
    }
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        help: false,
        version: false,
        smoke_render: false,
        mini: false,
        theme: None,
        cvd_safe: None,
        ascii_icons: false,
        state_dir: None,
    };
    let mut idx = 0;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if arg == "--help" || arg == "-h" {
            opts.help = true;
        } else if arg == "--version" || arg == "-V" {
            opts.version = true;
        } else if arg == "--smoke-render" {
            opts.smoke_render = true;
        } else if arg == "--mini" {
            opts.mini = true;
        } else if arg == "--ascii-icons" {
            opts.ascii_icons = true;
        } else if arg == "--theme" {
            idx += 1;
            let Some(val) = args.get(idx) else {
                return Err("missing value for --theme".to_owned());
            };
            opts.theme = Some(val.clone());
        } else if let Some(val) = arg.strip_prefix("--theme=") {
            opts.theme = Some(val.to_owned());
        } else if arg == "--cvd-safe" {
            if let Some(next) = args.get(idx + 1)
                && matches!(next.as_str(), "true" | "false" | "1" | "0")
            {
                opts.cvd_safe = Some(parse_bool(next)?);
                idx += 1;
            } else {
                opts.cvd_safe = Some(true);
            }
        } else if let Some(val) = arg.strip_prefix("--cvd-safe=") {
            opts.cvd_safe = Some(parse_bool(val)?);
        } else if arg == "--state-dir" {
            idx += 1;
            let Some(val) = args.get(idx) else {
                return Err("missing value for --state-dir".to_owned());
            };
            opts.state_dir = Some(PathBuf::from(val));
        } else if let Some(val) = arg.strip_prefix("--state-dir=") {
            opts.state_dir = Some(PathBuf::from(val));
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
        idx += 1;
    }
    Ok(opts)
}

fn print_help() {
    println!("srx-tui - Pure-Rust terminal UI for Sharbh");
    println!();
    println!("USAGE:");
    println!(
        "  srx-tui [--mini] [--theme <slug>] [--cvd-safe[=true|false]] [--ascii-icons] [--state-dir <path>]"
    );
    println!("  srx-tui [--mini] --smoke-render");
    println!("  srx-tui --help");
    println!("  srx-tui --version");
    println!();
    println!("FLAGS:");
    println!("  --mini              Start in compact single-pane mode for 80x24 SSH sessions");
    println!(
        "  --theme <slug>      Set theme (dark, light, hc-dark, hc-light, parchment, twilight, oled, system)"
    );
    println!("  --cvd-safe          Enable CVD-safe signal colors");
    println!("  --ascii-icons       Force ASCII-only status icons");
    println!("  --state-dir <path>  Connect to a live srxd daemon state directory");
}

struct RawTerminalGuard;

impl Drop for RawTerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
    }
}

fn run_interactive(opts: &CliOptions) -> io::Result<()> {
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
                        let _ = app.handle_slash_command(&text, default_ctx.clone());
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

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }
    if opts.version {
        println!("srx-tui {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if opts.smoke_render {
        let result = if opts.mini {
            smoke_render_mini_summary()
        } else {
            smoke_render_summary()
        };
        return match result {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    match run_interactive(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
