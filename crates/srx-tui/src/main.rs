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
use srx_tui::{TuiApp, render_app, smoke_render_summary};
use std::env;
use std::io;
use std::process::ExitCode;
use std::time::Duration;

fn print_help() {
    println!("srx-tui - Pure-Rust terminal UI for Sharbh");
    println!();
    println!("USAGE:");
    println!("  srx-tui [--smoke-render]");
    println!("  srx-tui --help");
    println!("  srx-tui --version");
}

fn run_interactive() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = TuiApp::new();

    let result = (|| -> io::Result<()> {
        loop {
            terminal.draw(|f| render_app(f, &app))?;
            if event::poll(Duration::from_millis(100))?
                && let Event::Key(key) = event::read()?
            {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('q'), KeyModifiers::CONTROL) => break,
                    (KeyCode::Tab, KeyModifiers::NONE) => {
                        app.active_pane = app.active_pane.next();
                    }
                    (KeyCode::BackTab, _) => app.composer.shift_tab(),
                    (KeyCode::Enter, KeyModifiers::ALT) => {
                        let _ = app.composer.submit_steer();
                    }
                    (KeyCode::Enter, _) => {
                        let _ = app.composer.submit_queue();
                    }
                    (KeyCode::Esc, _) => {
                        let _ = app.composer.tap_escape();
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
    })();

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();
    result
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-tui {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--smoke-render") {
        return match smoke_render_summary() {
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

    match run_interactive() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
