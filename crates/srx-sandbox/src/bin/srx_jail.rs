#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-jail` confinement wrapper binary.

use srx_proto::{EgressTier, SandboxTier, SessionId};
use srx_sandbox::{LocalSandboxProvider, SandboxProvider, SandboxSpec};
use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-jail {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let Some(sep) = args.iter().position(|a| a == "--") else {
        eprintln!("Usage: srx-jail --worktree <path> [--strict-airgap] -- <cmd> [args...]");
        return ExitCode::FAILURE;
    };
    let flags = &args[..sep];
    let command: Vec<String> = args[sep + 1..].to_vec();
    if command.is_empty() {
        eprintln!("ERROR: missing command after '--'.");
        return ExitCode::FAILURE;
    }
    let worktree = parse_flag(flags, "--worktree").unwrap_or_else(|| ".".to_owned());
    let strict = flags.iter().any(|a| a == "--strict-airgap");

    #[cfg(all(target_os = "linux", feature = "jail"))]
    {
        let plan = srx_sandbox_sys::JailPlan {
            worktree_root: worktree.clone(),
            read_only_mounts: vec![format!("{worktree}/plan")],
            command: command.clone(),
            clean_env: BTreeMap::new(),
            deny_network: strict,
            allow_loopback_port: None,
            use_seatbelt_if_available: false,
        };
        if let Err(err) = srx_sandbox_sys::apply_linux_jail_in_current_process(&plan) {
            eprintln!("ERROR: {err}");
            return ExitCode::FAILURE;
        }
    }

    let provider = LocalSandboxProvider::new(strict);
    let spec = SandboxSpec {
        session_id: SessionId([0u8; 16]),
        requested_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        worktree_root: worktree,
        read_only_mounts: Vec::new(),
        command,
        clean_env: BTreeMap::new(),
        wall_timeout: Duration::from_secs(60),
        memory_limit_bytes: 512 * 1024 * 1024,
        cpu_quota_percent: 100,
        max_pids: 64,
        local_ca_bundle_path: None,
        proxy_listen_addr: None,
    };
    match provider.spawn(&spec) {
        Ok(handle) => match provider.wait_child(&handle) {
            Ok(code) => {
                if let Ok(byte) = u8::try_from(code) {
                    ExitCode::from(byte)
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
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
