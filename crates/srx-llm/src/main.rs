#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-llm` CLI binary for offline catalog inspection and loopback engine probes.

use srx_llm::{LocalEndpointProbe, ModelCatalog, StaticModelCatalog};
use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("srx-llm - Airgap-safe LLM router utility");
    println!();
    println!("USAGE:");
    println!("  srx-llm catalog [--json]");
    println!("  srx-llm probe [--json]");
    println!("  srx-llm status");
    println!("  srx-llm --help");
    println!("  srx-llm --version");
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("--help");
    let as_json = args.iter().any(|a| a == "--json");

    match cmd {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-llm {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "catalog" => {
            let catalog = StaticModelCatalog::new();
            let digest = catalog.catalog_digest();
            let hex: String = digest.0.0.iter().map(|b| format!("{b:02x}")).collect();
            if as_json {
                let value = serde_json::json!({
                    "providers": catalog.provider_count(),
                    "models": catalog.models().len(),
                    "digest_sha256": hex,
                });
                println!("{value}");
            } else {
                println!(
                    "providers={} models={} digest={hex}",
                    catalog.provider_count(),
                    catalog.models().len()
                );
            }
            ExitCode::SUCCESS
        }
        "probe" => {
            let engines = LocalEndpointProbe::default().probe_all().await;
            if as_json {
                match serde_json::to_string(&engines) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("error: failed to serialize probe output: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            } else if engines.is_empty() {
                println!("no local LLM engines detected on loopback");
            } else {
                for engine in engines {
                    println!(
                        "{} 127.0.0.1:{} ({} ms, airgap_safe={})",
                        engine.engine, engine.port, engine.latency_ms, engine.airgap_local_safe
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "status" => {
            println!("srx-llm mode=no_auth local_infer=off");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            ExitCode::FAILURE
        }
    }
}
