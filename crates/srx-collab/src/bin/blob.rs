#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Lazy, sandboxed `srx-blob` worker binary (`ADR-0016`, `required-features = ["blob-iroh"]`).
//!
//! Keeps `rustls` and `iroh` completely out of `srxd`. Supports `--mode iroh-private`
//! (authenticated `iroh-blobs` transfers) and fails closed on `--mode bt-public` until
//! Phase 5 `--features blob-bt` ships a compliant BitTorrent peer-wire engine.

use srx_collab::iroh::IrohBlobNode;
use srx_proto::rpc_kind::{CMD_BLOB_WORKER_PROGRESS, CMD_BLOB_WORKER_SOFT_UNLOAD};
use srx_proto::{
    BlobError, BlobStageState, BlobWorkerProgress, FrameFlags, ProtoVersion, RpcEnvelope,
    StreamSeqTracker, decode_worker_frame, encode_worker_frame,
};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const MAX_BLOB_WORKER_FRAME_BYTES: usize = 1_048_576;
const MAX_IDLE_TIMEOUT_SECS: u64 = 86_400;

const fn is_invisible_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_cli_arg(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !is_invisible_cli_char(*c))
        .collect();
    if cleaned.len() <= 128 {
        return cleaned;
    }
    let mut end = 128;
    while !cleaned.is_char_boundary(end) {
        end -= 1;
    }
    cleaned[..end].to_owned()
}

fn validate_cli_dir(raw: &str, flag: &str) -> Result<PathBuf, String> {
    let path = Path::new(raw);
    if raw.is_empty()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_cli_char(c))
    {
        return Err(format!("invalid {flag} directory path"));
    }
    Ok(path.to_path_buf())
}

struct BlobCli {
    mode: String,
    staging_dir: PathBuf,
    cas_dir: PathBuf,
    seed_oneshot: Option<String>,
    idle_timeout_s: u64,
}

fn print_help() {
    println!("srx-blob - Isolated content-verified blob worker");
    println!();
    println!("USAGE:");
    println!(
        "  srx-blob --mode iroh-private --staging-dir <path> --cas-dir <path> [--seed-oneshot <hex>] [--idle-timeout-s <secs>]"
    );
    println!("  srx-blob --help");
    println!("  srx-blob --version");
}

fn parse_args() -> Result<Option<BlobCli>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(None);
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-blob {}", env!("CARGO_PKG_VERSION"));
        return Ok(None);
    }
    let mut mode = "iroh-private".to_owned();
    let mut staging_dir: Option<PathBuf> = None;
    let mut cas_dir: Option<PathBuf> = None;
    let mut seed_oneshot: Option<String> = None;
    let mut idle_timeout_s = 300u64;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                let val = args.get(i + 1).ok_or("missing value for --mode")?;
                mode = val.clone();
                i += 2;
            }
            "--staging-dir" => {
                let val = args.get(i + 1).ok_or("missing value for --staging-dir")?;
                staging_dir = Some(validate_cli_dir(val, "--staging-dir")?);
                i += 2;
            }
            "--cas-dir" => {
                let val = args.get(i + 1).ok_or("missing value for --cas-dir")?;
                cas_dir = Some(validate_cli_dir(val, "--cas-dir")?);
                i += 2;
            }
            "--seed-oneshot" => {
                let val = args.get(i + 1).ok_or("missing value for --seed-oneshot")?;
                if val.len() != 64
                    || !val.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                    || !val.bytes().any(|b| b != b'0')
                {
                    return Err(
                        "invalid --seed-oneshot digest: expected 64-char non-zero lowercase hex"
                            .to_owned(),
                    );
                }
                seed_oneshot = Some(val.clone());
                i += 2;
            }
            "--idle-timeout-s" => {
                let val = args
                    .get(i + 1)
                    .ok_or("missing value for --idle-timeout-s")?;
                idle_timeout_s = val
                    .parse()
                    .map_err(|_| format!("invalid --idle-timeout-s '{}'", sanitize_cli_arg(val)))?;
                if idle_timeout_s == 0 || idle_timeout_s > MAX_IDLE_TIMEOUT_SECS {
                    return Err(format!(
                        "--idle-timeout-s must be 1..={MAX_IDLE_TIMEOUT_SECS}"
                    ));
                }
                i += 2;
            }
            other => return Err(format!("unknown flag '{}'", sanitize_cli_arg(other))),
        }
    }
    let staging_dir = staging_dir.ok_or("missing required --staging-dir")?;
    let cas_dir = cas_dir.ok_or("missing required --cas-dir")?;
    Ok(Some(BlobCli {
        mode,
        staging_dir,
        cas_dir,
        seed_oneshot,
        idle_timeout_s,
    }))
}

fn emit_frame(seq: u64, kind: u16, body: Vec<u8>) -> Result<(), String> {
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        ext_bytes: Vec::new(),
        body_bytes: body,
    };
    let wire = encode_worker_frame(FrameFlags::empty(), seq, &env)
        .map_err(|e| format!("encode_worker_frame: {e}"))?;
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(&wire)
        .and_then(|()| stdout.flush())
        .map_err(|e| format!("write stdout frame: {e}"))
}

fn run_worker_pipe_loop() -> Result<(), String> {
    let mut buf = Vec::new();
    let mut stdin = io::stdin()
        .lock()
        .take((MAX_BLOB_WORKER_FRAME_BYTES as u64).saturating_add(1));
    stdin
        .read_to_end(&mut buf)
        .map_err(|e| format!("read stdin pipe: {e}"))?;
    if buf.len() > MAX_BLOB_WORKER_FRAME_BYTES {
        return Err("stdin worker frame exceeds 1 MiB limit".to_owned());
    }
    if buf.is_empty() {
        return Ok(());
    }
    let mut tracker = StreamSeqTracker::new();
    let (_hdr, env) =
        decode_worker_frame(&buf, &mut tracker).map_err(|e| format!("decode_worker_frame: {e}"))?;
    if env.kind == CMD_BLOB_WORKER_SOFT_UNLOAD {
        let progress = BlobWorkerProgress {
            transfer_id: [0u8; 16],
            state: BlobStageState::Stopped,
            bytes_done: 0,
            total_bytes: 0,
            peers: 0,
        };
        let body = serde_json::to_vec(&progress).map_err(|e| format!("encode progress: {e}"))?;
        emit_frame(1, CMD_BLOB_WORKER_PROGRESS, body)?;
        return Ok(());
    }
    Ok(())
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

    if cli.mode == "bt-public" {
        let err = BlobError::V2WirePeersUnsupported;
        let encoded =
            serde_json::to_string(&err).unwrap_or_else(|_| "v2_wire_peers_unsupported".into());
        eprintln!("ERROR: {encoded}");
        return ExitCode::from(3);
    }
    if cli.mode != "iroh-private" {
        eprintln!("ERROR: unsupported mode '{}'", sanitize_cli_arg(&cli.mode));
        return ExitCode::from(2);
    }

    let _ = &cli.staging_dir;
    if let Some(_hex) = cli.seed_oneshot {
        let node = match IrohBlobNode::start(&cli.cas_dir).await {
            Ok(n) => n,
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::FAILURE;
            }
        };
        let wait = std::time::Duration::from_secs(cli.idle_timeout_s.min(300));
        let _ = tokio::time::timeout(wait, tokio::signal::ctrl_c()).await;
        let _ = node.shutdown().await;
        return ExitCode::SUCCESS;
    }

    if let Err(err) = run_worker_pipe_loop() {
        eprintln!("ERROR: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
