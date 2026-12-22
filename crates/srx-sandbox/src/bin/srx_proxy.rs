#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-proxy` helper binary (`ScopedReverseProxy`, `OptInLocalCaMitm`, and `Argon2id` KDF).

use srx_sandbox::MIN_KDF_MEMORY_KIB;
use srx_sandbox::kdf::{MIN_KDF_ITERATIONS, MIN_KDF_PARALLELISM, derive_sync};
use srx_sandbox::proxy_server::{ProxyRunConfig, decode_hex_32, run_loopback_proxy};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::process::ExitCode;
use zeroize::Zeroizing;

const MAX_PROXY_CONFIG_BYTES: usize = 256 * 1024;

fn is_bidi_or_invisible_control(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'
            | '\u{0080}'..='\u{009F}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const fn unix_o_nofollow() -> i32 {
    0x0100
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    any(target_arch = "aarch64", target_arch = "arm")
))]
const fn unix_o_nofollow() -> i32 {
    0o100000
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const fn unix_o_nofollow() -> i32 {
    0o400000
}

fn print_help() {
    println!("srx-proxy - Isolated loopback reverse proxy and Argon2id KDF helper");
    println!();
    println!("USAGE:");
    println!("  srx-proxy --receipt-pubkey-hex <64-hex> --config-json <path>");
    println!("  srx-proxy --kdf-helper");
    println!("  srx-proxy --version");
    println!("  srx-proxy --help");
}

enum ProxyMode {
    Help,
    Version,
    KdfHelper,
    Serve {
        pubkey_hex: String,
        config_path: String,
    },
}

fn parse_proxy_args(args: &[String]) -> Result<ProxyMode, String> {
    let mut help = false;
    let mut version = false;
    let mut kdf_helper = false;
    let mut pubkey_hex: Option<String> = None;
    let mut config_path: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                help = true;
                i += 1;
            }
            "-V" | "--version" => {
                version = true;
                i += 1;
            }
            "--kdf-helper" => {
                kdf_helper = true;
                i += 1;
            }
            "--receipt-pubkey-hex" => {
                if pubkey_hex.is_some() {
                    return Err("duplicate flag: --receipt-pubkey-hex".to_owned());
                }
                let Some(val) = args.get(i + 1) else {
                    return Err("missing value for --receipt-pubkey-hex".to_owned());
                };
                pubkey_hex = Some(val.clone());
                i += 2;
            }
            "--config-json" => {
                if config_path.is_some() {
                    return Err("duplicate flag: --config-json".to_owned());
                }
                let Some(val) = args.get(i + 1) else {
                    return Err("missing value for --config-json".to_owned());
                };
                config_path = Some(val.clone());
                i += 2;
            }
            other => {
                return Err(format!("unknown flag '{other}'"));
            }
        }
    }

    if help {
        return Ok(ProxyMode::Help);
    }
    if version {
        return Ok(ProxyMode::Version);
    }
    if kdf_helper {
        if pubkey_hex.is_some() || config_path.is_some() {
            return Err(
                "--kdf-helper cannot be combined with --receipt-pubkey-hex or --config-json"
                    .to_owned(),
            );
        }
        return Ok(ProxyMode::KdfHelper);
    }
    let Some(pubkey_hex) = pubkey_hex else {
        return Err("missing required --receipt-pubkey-hex <64-hex>".to_owned());
    };
    let Some(config_path) = config_path else {
        return Err("missing required --config-json <path>".to_owned());
    };
    Ok(ProxyMode::Serve {
        pubkey_hex,
        config_path,
    })
}

fn read_bounded_regular_config(path: &str) -> Result<String, String> {
    if path.is_empty() || path.chars().any(is_bidi_or_invisible_control) {
        return Err("invalid --config-json path".to_owned());
    }
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed to stat --config-json '{path}': {e}"))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "--config-json '{path}' must be a regular non-symlink file"
        ));
    }
    if meta.len() > MAX_PROXY_CONFIG_BYTES as u64 {
        return Err(format!(
            "--config-json '{path}' exceeds {MAX_PROXY_CONFIG_BYTES} byte limit"
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("failed to open --config-json '{path}': {e}"))?;
    let open_meta = file
        .metadata()
        .map_err(|e| format!("failed to inspect --config-json '{path}': {e}"))?;
    if !open_meta.file_type().is_file() {
        return Err(format!(
            "--config-json '{path}' must be a regular non-symlink file"
        ));
    }
    if open_meta.len() > MAX_PROXY_CONFIG_BYTES as u64 {
        return Err(format!(
            "--config-json '{path}' exceeds {MAX_PROXY_CONFIG_BYTES} byte limit"
        ));
    }
    let mut buf = Vec::new();
    let cap = (MAX_PROXY_CONFIG_BYTES as u64).saturating_add(1);
    file.take(cap)
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read --config-json '{path}': {e}"))?;
    if buf.len() > MAX_PROXY_CONFIG_BYTES {
        return Err(format!(
            "--config-json '{path}' exceeds {MAX_PROXY_CONFIG_BYTES} byte limit"
        ));
    }
    String::from_utf8(buf)
        .map_err(|e| format!("--config-json '{path}' contains invalid UTF-8: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match parse_proxy_args(&args) {
        Ok(m) => m,
        Err(err) => {
            eprintln!("ERROR: {err}.");
            return ExitCode::FAILURE;
        }
    };
    let (pubkey_hex, config_path) = match mode {
        ProxyMode::Help => {
            print_help();
            return ExitCode::SUCCESS;
        }
        ProxyMode::Version => {
            println!("srx-proxy {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        ProxyMode::KdfHelper => return run_kdf_helper(),
        ProxyMode::Serve {
            pubkey_hex,
            config_path,
        } => (pubkey_hex, config_path),
    };
    let pubkey = match decode_hex_32(&pubkey_hex) {
        Ok(k) if k != [0u8; 32] => k,
        Ok(_) => {
            eprintln!("ERROR: --receipt-pubkey-hex must not be all-zero");
            return ExitCode::FAILURE;
        }
        Err(err) => {
            eprintln!("ERROR: invalid --receipt-pubkey-hex: {err}");
            return ExitCode::FAILURE;
        }
    };
    let raw_cfg = match read_bounded_regular_config(&config_path) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERROR: {err}");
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
