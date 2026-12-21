#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-proxy` helper binary (`ScopedReverseProxy`, `OptInLocalCaMitm`, and `Argon2id` KDF).

use srx_sandbox::MIN_KDF_MEMORY_KIB;
use srx_sandbox::kdf::{MIN_KDF_ITERATIONS, MIN_KDF_PARALLELISM, derive_sync};
use srx_sandbox::proxy_server::{ProxyRunConfig, decode_hex_32, run_loopback_proxy};
use std::io::{Read, Write};
use std::process::ExitCode;
use zeroize::Zeroizing;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-proxy {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--kdf-helper") {
        return run_kdf_helper();
    }
    let Some(pubkey_hex) = parse_flag(&args, "--receipt-pubkey-hex") else {
        eprintln!("ERROR: missing required --receipt-pubkey-hex <64-hex>.");
        return ExitCode::FAILURE;
    };
    let Some(config_path) = parse_flag(&args, "--config-json") else {
        eprintln!("ERROR: missing required --config-json <path>.");
        return ExitCode::FAILURE;
    };
    let pubkey = match decode_hex_32(&pubkey_hex) {
        Ok(k) => k,
        Err(err) => {
            eprintln!("ERROR: invalid --receipt-pubkey-hex: {err}");
            return ExitCode::FAILURE;
        }
    };
    let raw_cfg = match std::fs::read_to_string(&config_path) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERROR: failed to read --config-json '{config_path}': {err}");
            return ExitCode::FAILURE;
        }
    };
    let run_cfg: ProxyRunConfig = match serde_json::from_str(&raw_cfg) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("ERROR: invalid --config-json payload: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = srx_sandbox::proxy_server::build_rustls_client_config() {
        eprintln!("ERROR: TLS initialization failed: {err}");
        return ExitCode::FAILURE;
    }

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERROR: runtime init failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    let res = rt.block_on(run_loopback_proxy(run_cfg, pubkey, |addr| {
        println!("{{\"listen_addr\":\"{addr}\"}}");
        let _ = std::io::stdout().flush();
    }));
    if let Err(err) = res {
        eprintln!("ERROR: proxy exited with error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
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

fn run_kdf_helper() -> ExitCode {
    let mut salt = [0u8; 32];
    if let Err(err) = std::io::stdin().read_exact(&mut salt) {
        eprintln!("ERROR: failed to read 32-byte salt from stdin pipe: {err}");
        return ExitCode::FAILURE;
    }
    const MAX_PASSPHRASE_BYTES: usize = 4096;
    let mut pass_buf = Zeroizing::new(Vec::new());
    if let Err(err) = std::io::stdin()
        .take((MAX_PASSPHRASE_BYTES + 1) as u64)
        .read_to_end(&mut pass_buf)
    {
        eprintln!("ERROR: failed to read passphrase from stdin pipe: {err}");
        return ExitCode::FAILURE;
    }
    if pass_buf.len() > MAX_PASSPHRASE_BYTES {
        eprintln!("ERROR: passphrase exceeds {MAX_PASSPHRASE_BYTES} byte limit.");
        return ExitCode::FAILURE;
    }
    let key = match derive_sync(
        &pass_buf,
        &salt,
        MIN_KDF_MEMORY_KIB,
        MIN_KDF_ITERATIONS,
        MIN_KDF_PARALLELISM,
    ) {
        Ok(k) => k,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = std::io::stdout().write_all(key.as_ref()) {
        eprintln!("ERROR: failed to write derived key to stdout pipe: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
