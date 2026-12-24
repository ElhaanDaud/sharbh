#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Persistent `srx-mesh` worker binary multiplexing `iroh_blobs::ALPN` and `sharbh/mesh/1`
//! (`design/mesh.md`, `required-features = ["compute-mesh"]`).
//!
//! Keeps `iroh` and `rustls` completely out of `srxd`. Exits cleanly with `0 MiB` `iroh` RSS
//! under `--egress airgap-local` (the fail-closed default).

use iroh::{RelayMap, RelayUrl};
use srx_collab::compute::{
    DaemonBridgeMeshFrameHandler, DefaultMeshFrameHandler, DefaultTensorFrameHandler,
    MESH_HEARTBEAT_INTERVAL_MS, MESH_HEARTBEAT_TTL_MS, MeshFrameHandler, MeshLeaseTracker,
    MeshProtocolHandler, RelayUsageLedger, TensorProtocolHandler, current_unix_ms,
    parse_ed25519_hex,
};
use srx_collab::iroh::{IrohBlobNode, relay_mode_for_egress};
use srx_proto::{EgressTier, MESH_ALPN, TENSOR_ALPN};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

const MAX_IDLE_TIMEOUT_SECS: u64 = 86_400;

struct MeshCli {
    store_dir: PathBuf,
    data_dir: PathBuf,
    staging_dir: PathBuf,
    worker_sock: Option<PathBuf>,
    egress: EgressTier,
    relay_url: Option<String>,
    allow_relay_bulk: bool,
    allowed_peers: BTreeSet<[u8; 32]>,
    enable_tensor: bool,
    idle_timeout_s: Option<u64>,
}

fn validate_clean_dir(raw: &str, flag: &str) -> Result<PathBuf, String> {
    let path = Path::new(raw);
    if raw.is_empty()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || raw.chars().any(char::is_control)
    {
        return Err(format!("invalid {flag} path"));
    }
    Ok(path.to_path_buf())
}

fn print_help() {
    println!("srx-mesh - Persistent authenticated iroh compute-mesh transport worker");
    println!();
    println!("USAGE:");
    println!(
        "  srx-mesh --store-dir <path> --data-dir <path> --staging-dir <path> [--worker-sock <path>] [--egress <airgap-local|lan-vpn-mesh|internet-relay>] [--relay-url <url>] [--allow-relay-bulk] [--allow-peer <64-hex>]... [--enable-tensor] [--idle-timeout-s <secs>]"
    );
    println!("  srx-mesh --help");
    println!("  srx-mesh --version");
}

fn parse_egress(raw: &str) -> Result<EgressTier, String> {
    match raw {
        "airgap-local" => Ok(EgressTier::AirgapLocal),
        "lan-vpn-mesh" => Ok(EgressTier::LanVpnMesh),
        "internet-relay" => Ok(EgressTier::InternetRelay),
        other => Err(format!("invalid --egress value '{other}'")),
    }
}

fn parse_args() -> Result<Option<MeshCli>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(None);
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-mesh {}", env!("CARGO_PKG_VERSION"));
        return Ok(None);
    }

    let mut store_dir: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut staging_dir: Option<PathBuf> = None;
    let mut worker_sock: Option<PathBuf> = None;
    let mut egress = EgressTier::AirgapLocal;
    let mut relay_url: Option<String> = None;
    let mut allow_relay_bulk = false;
    let mut allowed_peers = BTreeSet::new();
    let mut enable_tensor = false;
    let mut idle_timeout_s: Option<u64> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--store-dir" => {
                let v = args.get(i + 1).ok_or("missing value for --store-dir")?;
                store_dir = Some(validate_clean_dir(v, "--store-dir")?);
                i += 2;
            }
            "--data-dir" => {
                let v = args.get(i + 1).ok_or("missing value for --data-dir")?;
                data_dir = Some(validate_clean_dir(v, "--data-dir")?);
                i += 2;
            }
            "--staging-dir" => {
                let v = args.get(i + 1).ok_or("missing value for --staging-dir")?;
                staging_dir = Some(validate_clean_dir(v, "--staging-dir")?);
                i += 2;
            }
            "--worker-sock" => {
                let v = args.get(i + 1).ok_or("missing value for --worker-sock")?;
                worker_sock = Some(validate_clean_dir(v, "--worker-sock")?);
                i += 2;
            }
            "--egress" => {
                let v = args.get(i + 1).ok_or("missing value for --egress")?;
                egress = parse_egress(v)?;
                i += 2;
            }
            "--relay-url" => {
                let v = args.get(i + 1).ok_or("missing value for --relay-url")?;
                relay_url = Some(v.clone());
                i += 2;
            }
            "--allow-relay-bulk" => {
                allow_relay_bulk = true;
                i += 1;
            }
            "--allow-peer" => {
                let v = args.get(i + 1).ok_or("missing value for --allow-peer")?;
                let key = parse_ed25519_hex(v).map_err(|e| format!("invalid --allow-peer: {e}"))?;
                allowed_peers.insert(key);
                i += 2;
            }
            "--enable-tensor" => {
                enable_tensor = true;
                i += 1;
            }
            "--idle-timeout-s" => {
                let v = args
                    .get(i + 1)
                    .ok_or("missing value for --idle-timeout-s")?;
                let secs: u64 = v
                    .parse()
                    .map_err(|_| format!("invalid --idle-timeout-s '{v}'"))?;
                if secs == 0 || secs > MAX_IDLE_TIMEOUT_SECS {
                    return Err(format!(
                        "--idle-timeout-s must be 1..={MAX_IDLE_TIMEOUT_SECS}"
                    ));
                }
                idle_timeout_s = Some(secs);
                i += 2;
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
    }

    if egress == EgressTier::AirgapLocal {
        return Ok(Some(MeshCli {
            store_dir: store_dir.unwrap_or_default(),
            data_dir: data_dir.unwrap_or_default(),
            staging_dir: staging_dir.unwrap_or_default(),
            worker_sock,
            egress,
            relay_url,
            allow_relay_bulk,
            allowed_peers,
            enable_tensor,
            idle_timeout_s,
        }));
    }

    let store_dir = store_dir.ok_or("missing required --store-dir")?;
    let data_dir = data_dir.ok_or("missing required --data-dir")?;
    let staging_dir = staging_dir.ok_or("missing required --staging-dir")?;
    Ok(Some(MeshCli {
        store_dir,
        data_dir,
        staging_dir,
        worker_sock,
        egress,
        relay_url,
        allow_relay_bulk,
        allowed_peers,
        enable_tensor,
        idle_timeout_s,
    }))
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return ExitCode::from(2);
        }
    };

    if cli.egress == EgressTier::AirgapLocal {
        println!("{{\"status\":\"stopped\",\"reason\":\"airgap-local\",\"iroh_rss_mib\":0}}");
        return ExitCode::SUCCESS;
    }

    if let Err(err) = std::fs::create_dir_all(&cli.staging_dir) {
        eprintln!("ERROR: create staging dir: {err}");
        return ExitCode::FAILURE;
    }

    let relay_ledger =
        (cli.egress == EgressTier::InternetRelay).then(|| RelayUsageLedger::new(&cli.data_dir));
    let custom_relay = if cli.egress == EgressTier::InternetRelay {
        match cli.relay_url.as_deref() {
            Some(raw) => match RelayUrl::from_str(raw) {
                Ok(url) => Some(RelayMap::from(url)),
                Err(e) => {
                    eprintln!("ERROR: invalid --relay-url: {e}");
                    return ExitCode::from(2);
                }
            },
            None => None,
        }
    } else {
        None
    };

    let relay_mode = match relay_mode_for_egress(cli.egress, custom_relay) {
        Ok(mode) => mode,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return ExitCode::FAILURE;
        }
    };

    let leases = Arc::new(MeshLeaseTracker::new());
    let frame_handler: Arc<dyn MeshFrameHandler> = match cli.worker_sock {
        Some(sock) => Arc::new(DaemonBridgeMeshFrameHandler::new(
            sock,
            relay_ledger,
            cli.allow_relay_bulk,
        )),
        None => Arc::new(DefaultMeshFrameHandler),
    };
    let handler = MeshProtocolHandler::new(
        leases.clone(),
        Some(cli.allowed_peers.clone()),
        frame_handler,
    );
    let node = if cli.enable_tensor {
        let tensor_handler = TensorProtocolHandler::new(
            cli.allowed_peers.clone(),
            Arc::new(DefaultTensorFrameHandler),
        );
        match IrohBlobNode::start_with_mesh_and_tensor(
            &cli.store_dir,
            handler,
            tensor_handler,
            relay_mode,
        )
        .await
        {
            Ok(n) => n,
            Err(err) => {
                eprintln!("ERROR: start srx-mesh: {err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        match IrohBlobNode::start_with_mesh(&cli.store_dir, handler, relay_mode).await {
            Ok(n) => n,
            Err(err) => {
                eprintln!("ERROR: start srx-mesh: {err}");
                return ExitCode::FAILURE;
            }
        }
    };

    let addr_json =
        serde_json::to_string(&node.endpoint_addr()).unwrap_or_else(|_| "{}".to_owned());
    let alpn = String::from_utf8_lossy(MESH_ALPN);
    let allowed_count = cli.allowed_peers.len();
    if cli.enable_tensor {
        let tensor_alpn = String::from_utf8_lossy(TENSOR_ALPN);
        println!(
            "{{\"endpoint_id\":\"{}\",\"endpoint_addr\":{addr_json},\"alpn\":\"{alpn}\",\"tensor_alpn\":\"{tensor_alpn}\",\"allowed_peer_count\":{allowed_count}}}",
            node.endpoint_id()
        );
    } else {
        println!(
            "{{\"endpoint_id\":\"{}\",\"endpoint_addr\":{addr_json},\"alpn\":\"{alpn}\",\"allowed_peer_count\":{allowed_count}}}",
            node.endpoint_id()
        );
    }

    let reaper_leases = leases.clone();
    let reaper = tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(MESH_HEARTBEAT_INTERVAL_MS));
        loop {
            tick.tick().await;
            let _ = reaper_leases.reap_expired(current_unix_ms(), MESH_HEARTBEAT_TTL_MS);
        }
    });

    if let Some(secs) = cli.idle_timeout_s {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = tokio::time::sleep(Duration::from_secs(secs)) => {}
        }
    } else {
        let _ = tokio::signal::ctrl_c().await;
    }

    reaper.abort();
    let _ = node.shutdown().await;
    ExitCode::SUCCESS
}
