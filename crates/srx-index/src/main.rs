#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_index::{SearchIndex, SqliteSearchIndex};
use srx_onnx::OfflineEmbedder;
use srx_proto::TrustRank;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

fn print_help() {
    println!("srx-index - Sharbh hybrid FTS5 and vector RRF search index");
    println!("Usage:");
    println!("  srx-index smoke");
    println!("  srx-index status --db <path>");
    println!("  srx-index --version | --help");
}

fn run_smoke() -> Result<(), String> {
    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .map_err(|e| e.to_string())?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|e| e.to_string())?;
    let hits = rt
        .block_on(async {
            idx.index_blob(
                "crates/srx/src/main.rs",
                "Sharbh pure-Rust ADE control daemon",
                TrustRank::RepoUnverified,
                1,
            )
            .await?;
            idx.search_rrf("pure-Rust ADE", 5, 0.0).await
        })
        .map_err(|e| e.to_string())?;
    let (chunks, vecs) = idx.counts().map_err(|e| e.to_string())?;
    println!(
        "srx-index smoke: chunks={chunks} vecs={vecs} hits={} fts5_fallback=true",
        hits.len()
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };
    match cmd {
        "--help" | "-h" => {
            print_help();
            Ok(())
        }
        "--version" | "-V" => {
            println!("srx-index {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "smoke" => run_smoke(),
        "status" => {
            let db_path = args
                .windows(2)
                .find(|w| w[0] == "--db")
                .map(|w| w[1].as_str())
                .ok_or_else(|| "missing --db <path>".to_owned())?;
            let idx = SqliteSearchIndex::open(
                Path::new(db_path),
                Arc::new(OfflineEmbedder::unavailable()),
            )
            .map_err(|e| e.to_string())?;
            let (chunks, vecs) = idx.counts().map_err(|e| e.to_string())?;
            println!("srx-index status: db={db_path} chunks={chunks} vecs={vecs}");
            Ok(())
        }
        other => Err(format!("unknown subcommand: {other}")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
