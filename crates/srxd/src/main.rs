#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Resident `srxd` control-plane daemon binary.

use srxd::{DaemonConfig, DaemonRuntime};
use std::path::PathBuf;
use std::process::ExitCode;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srxd {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let state_dir = parse_flag(&args, "--state-dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_state_dir);
    let workspace_root = parse_flag(&args, "--workspace")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let once_ready_print = args.iter().any(|a| a == "--once-ready-print");

    let runtime = match DaemonRuntime::open(DaemonConfig::zero_config(state_dir, workspace_root)) {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return ExitCode::FAILURE;
        }
    };

    if once_ready_print {
        match runtime.status() {
            Ok(status) => match serde_json::to_string(&status) {
                Ok(json) => println!("{json}"),
                Err(err) => {
                    eprintln!("ERROR: failed to serialize daemon status: {err}");
                    return ExitCode::FAILURE;
                }
            },
            Err(err) => {
                eprintln!("ERROR: {err}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }

    if let Err(err) = tokio::signal::ctrl_c().await {
        eprintln!("ERROR: signal handler failed: {err}");
        return ExitCode::FAILURE;
    }
    let _ = runtime.drain_outbox();
    ExitCode::SUCCESS
}

fn default_state_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME") {
        return PathBuf::from(xdg).join("srx/daemon");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/state/srx/daemon");
    }
    std::env::temp_dir().join("srx-daemon")
}

fn parse_flag(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            return args.get(i + 1).cloned();
        }
        i += 1;
    }
    None
}
