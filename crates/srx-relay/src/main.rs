#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-relay` CLI binary for `serve`, lazy `bridge`, and `--config`.

use srx_proto::EgressTier;
use srx_relay::{
    BlindTlsRelayServer, BridgeConfig, GatewayConfig, RelayConfig, UpstreamProxy, parse_host_port,
    serve_bridge, serve_gateway,
};
use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Notify;

fn print_help() {
    println!("srx-relay - Blind-TLS SNI relay, push-box hub, and mobile/web client gateway");
    println!();
    println!("USAGE:");
    println!("  srx-relay serve [--config <path>] [--dry-run]");
    println!(
        "  srx-relay bridge [--egress airgap|lan|relay] [--listen 127.0.0.1:7841] [--allow-lan] [--state-dir <path>] [--relay-upstream <host:port>] [--http-proxy <addr> | --socks5-proxy <addr>] [--dry-run]"
    );
    println!(
        "  srx-relay gateway --state-dir <path> [--listen 127.0.0.1:7840] [--token <tok>] [--allowed-origin <origin>] [--allow-lan] [--dry-run]"
    );
    println!("  srx-relay --config <path>");
    println!("  srx-relay --help");
    println!("  srx-relay --version");
}

fn next_flag_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    let Some(val) = args.get(*idx + 1) else {
        return Err(format!("missing value for {flag}"));
    };
    *idx += 1;
    Ok(val.clone())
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

    let (mode, rest) = match args.first().map(String::as_str) {
        Some("bridge") => ("bridge", &args[1..]),
        Some("gateway") => ("gateway", &args[1..]),
        Some("serve") => ("serve", &args[1..]),
        Some("--config") | Some("--dry-run") | None => ("serve", args.as_slice()),
        Some(other) => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            return ExitCode::FAILURE;
        }
    };

    if mode == "gateway" {
        let mut state_dir = PathBuf::from(".srx/daemon");
        let mut listen_addr = "127.0.0.1:7840".to_owned();
        let mut bearer_token = None;
        let mut allowed_origin = None;
        let mut allow_lan = false;
        let mut dry_run = false;
        let mut i = 0usize;
        while i < rest.len() {
            match rest[i].as_str() {
                "--state-dir" => match next_flag_value(rest, &mut i, "--state-dir") {
                    Ok(v) => state_dir = PathBuf::from(v),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--listen" => match next_flag_value(rest, &mut i, "--listen") {
                    Ok(v) => listen_addr = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--token" => match next_flag_value(rest, &mut i, "--token") {
                    Ok(v) => bearer_token = Some(v),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--allowed-origin" => match next_flag_value(rest, &mut i, "--allowed-origin") {
                    Ok(v) => allowed_origin = Some(v),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--allow-lan" => allow_lan = true,
                "--dry-run" => dry_run = true,
                other => {
                    eprintln!("error: unknown gateway option '{other}'");
                    return ExitCode::FAILURE;
                }
            }
            i += 1;
        }
        let cfg = GatewayConfig {
            listen_addr: listen_addr.clone(),
            state_dir,
            bearer_token,
            allow_lan,
            allowed_origin,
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
        let mut egress = "airgap".to_owned();
        let mut listen_addr = "127.0.0.1:7841".to_owned();
        let mut allow_lan = false;
        let mut state_dir: Option<PathBuf> = None;
        let mut relay_upstream: Option<(String, u16)> = None;
        let mut upstream_proxy = UpstreamProxy::Direct;
        let mut dry_run = false;
        let mut i = 0usize;
        while i < rest.len() {
            match rest[i].as_str() {
                "--egress" => match next_flag_value(rest, &mut i, "--egress") {
                    Ok(v) => egress = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--listen" => match next_flag_value(rest, &mut i, "--listen") {
                    Ok(v) => listen_addr = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--allow-lan" => allow_lan = true,
                "--state-dir" => match next_flag_value(rest, &mut i, "--state-dir") {
                    Ok(v) => state_dir = Some(PathBuf::from(v)),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--relay-upstream" => match next_flag_value(rest, &mut i, "--relay-upstream") {
                    Ok(v) => match parse_host_port(&v) {
                        Ok(hp) => relay_upstream = Some(hp),
                        Err(e) => {
                            eprintln!("error: {e}");
                            return ExitCode::FAILURE;
                        }
                    },
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--http-proxy" => match next_flag_value(rest, &mut i, "--http-proxy") {
                    Ok(v) => match v.parse::<SocketAddr>() {
                        Ok(addr) => upstream_proxy = UpstreamProxy::HttpConnect(addr),
                        Err(_) => {
                            eprintln!("error: invalid --http-proxy socket address '{v}'");
                            return ExitCode::FAILURE;
                        }
                    },
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--socks5-proxy" => match next_flag_value(rest, &mut i, "--socks5-proxy") {
                    Ok(v) => match v.parse::<SocketAddr>() {
                        Ok(addr) => upstream_proxy = UpstreamProxy::Socks5(addr),
                        Err(_) => {
                            eprintln!("error: invalid --socks5-proxy socket address '{v}'");
                            return ExitCode::FAILURE;
                        }
                    },
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "--dry-run" => dry_run = true,
                other => {
                    eprintln!("error: unknown bridge option '{other}'");
                    return ExitCode::FAILURE;
                }
            }
            i += 1;
        }
        let egress_tier = match egress.as_str() {
            "airgap" => EgressTier::AirgapLocal,
            "lan" => EgressTier::LanVpnMesh,
            "relay" => EgressTier::InternetRelay,
            other => {
                eprintln!(
                    "error: invalid --egress value '{other}' (expected airgap, lan, or relay)"
                );
                return ExitCode::FAILURE;
            }
        };
        let cfg = BridgeConfig {
            egress: egress_tier,
            listen_addr: listen_addr.clone(),
            allow_lan,
            state_dir,
            relay_upstream,
            upstream_proxy,
            host_node_id: None,
        };
        if let Err(e) = cfg.validate() {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
        if dry_run {
            // Exact prefix checked by `srxd` relay probe.
            println!("srx-relay bridge ready (egress={egress}, dry_run=true)");
            return ExitCode::SUCCESS;
        }
        if egress_tier == EgressTier::AirgapLocal {
            eprintln!("error: bridge sockets stay closed in airgap mode");
            return ExitCode::FAILURE;
        }
        let listener = match TcpListener::bind(&listen_addr).await {
            Ok(l) => l,
            Err(e) => {
                eprintln!("error: bind failed on {listen_addr}: {e}");
                return ExitCode::FAILURE;
            }
        };
        println!("srx-relay bridge ready (egress={egress}, listen={listen_addr})");
        let shutdown = Arc::new(Notify::new());
        return match serve_bridge(cfg, listener, shutdown).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let mut config_path = None;
    let mut dry_run = false;
    let mut i = 0usize;
    while i < rest.len() {
        match rest[i].as_str() {
            "--config" => match next_flag_value(rest, &mut i, "--config") {
                Ok(v) => config_path = Some(PathBuf::from(v)),
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            },
            "--dry-run" => dry_run = true,
            other => {
                eprintln!("error: unknown serve option '{other}'");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }
    let config = match config_path {
        Some(path) => match RelayConfig::load_file(&path) {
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
