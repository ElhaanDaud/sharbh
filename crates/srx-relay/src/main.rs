#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-relay` CLI binary supporting `serve`, lazy `bridge`, and `--config`.

use srx_relay::{BlindTlsRelayServer, GatewayConfig, RelayConfig, serve_gateway};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Notify;

fn print_help() {
    println!("srx-relay - Blind-TLS SNI relay, push-box hub, and Flutter client gateway");
    println!();
    println!("USAGE:");
    println!("  srx-relay serve [--config <path>] [--dry-run]");
    println!("  srx-relay bridge [--egress airgap|lan|relay] [--dry-run]");
    println!(
        "  srx-relay gateway --state-dir <path> [--listen 127.0.0.1:7840] [--token <tok>] [--allow-lan] [--dry-run]"
    );
    println!("  srx-relay --config <path>");
    println!("  srx-relay --help");
    println!("  srx-relay --version");
}

fn parse_flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == flag {
            return iter.next().cloned();
        }
    }
    None
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-relay {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let dry_run = args.iter().any(|a| a == "--dry-run");
    let mode = match args.first().map(String::as_str) {
        Some("bridge") => "bridge",
        Some("gateway") => "gateway",
        Some("serve") | Some("--config") | None => "serve",
        Some(other) => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            return ExitCode::FAILURE;
        }
    };

    if mode == "gateway" {
        let state_dir = parse_flag_value(&args, "--state-dir")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".srx/daemon"));
        let listen_addr =
            parse_flag_value(&args, "--listen").unwrap_or_else(|| "127.0.0.1:7840".to_owned());
        let bearer_token = parse_flag_value(&args, "--token");
        let allow_lan = args.iter().any(|a| a == "--allow-lan");
        let cfg = GatewayConfig {
            listen_addr: listen_addr.clone(),
            state_dir,
            bearer_token,
            allow_lan,
            allowed_origin: None,
        };
        if let Err(e) = cfg.validate() {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
        if dry_run {
            println!("srx-relay gateway dry-run OK: listen={listen_addr} allow_lan={allow_lan}");
            return ExitCode::SUCCESS;
        }
        let listener = match TcpListener::bind(&listen_addr).await {
            Ok(l) => l,
            Err(e) => {
                eprintln!("error: bind failed on {listen_addr}: {e}");
                return ExitCode::FAILURE;
            }
        };
        let shutdown = Arc::new(Notify::new());
        return match serve_gateway(cfg, listener, shutdown).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    if mode == "bridge" {
        let egress = parse_flag_value(&args, "--egress").unwrap_or_else(|| "airgap".to_owned());
        if !matches!(egress.as_str(), "airgap" | "lan" | "relay") {
            eprintln!("error: invalid --egress value '{egress}' (expected airgap, lan, or relay)");
            return ExitCode::FAILURE;
        }
        if egress == "airgap" && !dry_run {
            eprintln!("error: bridge sockets stay closed in airgap mode");
            return ExitCode::FAILURE;
        }
        println!("srx-relay bridge ready (egress={egress}, dry_run={dry_run})");
        return ExitCode::SUCCESS;
    }

    let config = match parse_flag_value(&args, "--config") {
        Some(path) => match RelayConfig::load_file(&PathBuf::from(path)) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => RelayConfig::default(),
    };

    if dry_run {
        println!(
            "srx-relay serve dry-run OK: listen={} max_client_hello={} timeout_ms={}",
            config.listen_addr, config.max_client_hello_bytes, config.handshake_timeout_ms
        );
        return ExitCode::SUCCESS;
    }

    let server = match BlindTlsRelayServer::new(config.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let listener = match TcpListener::bind(&config.listen_addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: bind failed on {}: {e}", config.listen_addr);
            return ExitCode::FAILURE;
        }
    };
    match server.serve(listener).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
