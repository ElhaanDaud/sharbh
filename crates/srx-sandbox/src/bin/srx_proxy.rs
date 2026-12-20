#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-proxy` helper binary (`ScopedReverseProxy`, `OptInLocalCaMitm`, and `Argon2id` KDF).

use srx_sandbox::MIN_KDF_MEMORY_KIB;
use srx_sandbox::kdf::{MIN_KDF_ITERATIONS, MIN_KDF_PARALLELISM, derive_sync};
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
    let listen = parse_flag(&args, "--listen").unwrap_or_else(|| "127.0.0.1:0".to_owned());
    let mode = parse_flag(&args, "--mode").unwrap_or_else(|| "reverse-proxy".to_owned());
    if mode != "reverse-proxy" && mode != "mitm" {
        eprintln!("ERROR: invalid --mode value '{mode}'. Use 'reverse-proxy' or 'mitm'.");
        return ExitCode::FAILURE;
    }
    if let Err(err) = srx_sandbox::proxy_server::build_rustls_client_config() {
        eprintln!("ERROR: TLS initialization failed: {err}");
        return ExitCode::FAILURE;
    }
    println!("{{\"status\":\"ready\",\"mode\":\"{mode}\",\"listen\":\"{listen}\"}}");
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
