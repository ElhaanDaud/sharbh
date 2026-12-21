#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_icons::theme::ThemeId;
use srx_ui::{DesktopShell, HeadlessDesktopBackend, UiDaemonBridge, parse_theme_slug};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

fn print_help() {
    println!("srx-ui - Sharbh desktop and TV kiosk shell");
    println!("Usage:");
    println!("  srx-ui --smoke-render [--kiosk-tv] [--theme <slug>] [--state-dir <path>]");
    println!("  srx-ui --headless-bench [--frames <N>] [--theme <slug>]");
    println!("  srx-ui --live-status --state-dir <path> [--json] [--kiosk-tv]");
    println!("  srx-ui --version | --help");
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut smoke_render = false;
    let mut headless_bench = false;
    let mut live_status = false;
    let mut as_json = false;
    let mut state_dir: Option<PathBuf> = None;
    let mut kiosk_tv = false;
    let mut frames: u64 = 1000;
    let mut theme_id = ThemeId::Dark;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("srx-ui {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--smoke-render" => smoke_render = true,
            "--headless-bench" => headless_bench = true,
            "--live-status" => live_status = true,
            "--json" => as_json = true,
            "--kiosk-tv" => kiosk_tv = true,
            "--state-dir" => {
                let Some(raw) = args.get(i + 1) else {
                    return Err("missing value for --state-dir".to_owned());
                };
                state_dir = Some(PathBuf::from(raw));
                i += 1;
            }
            "--frames" => {
                let Some(raw) = args.get(i + 1) else {
                    return Err("missing value for --frames".to_owned());
                };
                frames = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --frames value: {raw}"))?;
                if frames == 0 || frames > 1_000_000 {
                    return Err("--frames must be between 1 and 1000000".to_owned());
                }
                i += 1;
            }
            "--theme" => {
                let Some(slug) = args.get(i + 1) else {
                    return Err("missing value for --theme".to_owned());
                };
                theme_id = parse_theme_slug(slug)
                    .ok_or_else(|| format!("unknown --theme slug: {slug}"))?;
                i += 1;
            }
            other => {
                return Err(format!("unknown argument: {other}"));
            }
        }
        i += 1;
    }

    let backend = Box::new(HeadlessDesktopBackend::default());
    let mut shell = DesktopShell::new(backend, kiosk_tv, theme_id);

    if live_status {
        let Some(dir) = state_dir else {
            return Err("missing required --state-dir for --live-status".to_owned());
        };
        shell.attach_daemon(dir);
        let state = shell.sync_daemon().map_err(|e| e.to_string())?;
        if as_json {
            let encoded = serde_json::to_string(state).map_err(|e| e.to_string())?;
            println!("{encoded}");
        } else {
            println!(
                "srx-ui live: connected={} worktrees={} runs={} sessions={} pending_approvals={} pairs={} proto={}.{}",
                state.connected,
                state.worktrees.len(),
                state.runs.len(),
                state.sessions.len(),
                state.pending_approval_count,
                state.paired_devices.len(),
                state.daemon_proto.major,
                state.daemon_proto.minor
            );
        }
        return Ok(());
    }

    if headless_bench {
        let start = Instant::now();
        for idx in 0..frames {
            let _frame = shell.render_frame(idx).map_err(|e| e.to_string())?;
        }
        let elapsed_ms = start.elapsed().as_millis();
        println!(
            "srx-ui bench: frames={frames} theme={} elapsed_ms={elapsed_ms} webviews={}",
            theme_id.slug(),
            shell.webview_count()
        );
        return Ok(());
    }

    if smoke_render || args.is_empty() {
        if let Some(dir) = state_dir {
            let bridge = UiDaemonBridge::new(dir);
            let _ = bridge.sync_into(&mut shell);
            let summary = shell.smoke_summary().map_err(|e| e.to_string())?;
            println!(
                "srx-ui smoke: backend={} theme={} mode={:?} kiosk_tv={} webviews={} size={}x{} idle_hz={} proto={}.{}",
                summary.backend,
                summary.theme_slug,
                summary.mode,
                summary.kiosk_tv,
                summary.webview_count,
                summary.width,
                summary.height,
                summary.tick_hz_idle,
                summary.daemon_proto.major,
                summary.daemon_proto.minor
            );
            println!(
                "srx-ui daemon: connected={} worktrees={} sessions={} pending_approvals={}",
                shell.daemon_snapshot.connected,
                shell.daemon_snapshot.worktrees.len(),
                shell.daemon_snapshot.sessions.len(),
                shell.daemon_snapshot.pending_approvals
            );
            return Ok(());
        }
        let summary = shell.smoke_summary().map_err(|e| e.to_string())?;
        println!(
            "srx-ui smoke: backend={} theme={} mode={:?} kiosk_tv={} webviews={} size={}x{} idle_hz={} proto={}.{}",
            summary.backend,
            summary.theme_slug,
            summary.mode,
            summary.kiosk_tv,
            summary.webview_count,
            summary.width,
            summary.height,
            summary.tick_hz_idle,
            summary.daemon_proto.major,
            summary.daemon_proto.minor
        );
        return Ok(());
    }

    print_help();
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
