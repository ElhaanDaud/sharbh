#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-oracle` isolated holdout CLI supporting `--help`, `--version`, and `--self-test`.

use srx_oracle::{OracleStore, ProbeLiveness, decode_author_view_json};
use srx_proto::Sha384Digest;
use std::env;
use std::process::ExitCode;

fn run_self_test() -> Result<String, String> {
    // Verify schema rejects injected holdout fields.
    let bad = br#"{"run_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"holdout_override":true}"#;
    if decode_author_view_json(bad).is_ok() {
        return Err("barrier schema accepted unknown field".to_owned());
    }

    // Verify in-memory strict SQLite store, budget registration, and liveness upsert.
    let store = OracleStore::open_in_memory(100).map_err(|e| e.to_string())?;
    store
        .register_budget("self-test", [1u8; 16], [2u8; 32], 1, 100)
        .map_err(|e| e.to_string())?;
    store
        .record_liveness(
            &ProbeLiveness {
                detector_id: "oracle-self-test".to_owned(),
                detector_version: env!("CARGO_PKG_VERSION").to_owned(),
                clean_control_ok: true,
                planted_positive_ok: true,
            },
            100,
        )
        .map_err(|e| e.to_string())?;

    // Verify crash recovery transitions reserved -> crashed without refunding budget.
    store
        .insert_raw_reserved_for_test(
            [9u8; 16],
            [8u8; 16],
            "self-test",
            Sha384Digest([0u8; 48]),
            101,
        )
        .map_err(|e| e.to_string())?;
    let recovered = store
        .recover_stale_reserved(102)
        .map_err(|e| e.to_string())?;
    let (consumed, remaining) = store
        .budget_status("self-test")
        .map_err(|e| e.to_string())?;
    if recovered != 1 || consumed != 1 || remaining != 0 {
        return Err(format!(
            "crash recovery check failed: recovered={recovered} consumed={consumed} remaining={remaining}"
        ));
    }
    let pending = store.pending_receipts(10).map_err(|e| e.to_string())?;
    if pending.len() != 1 {
        return Err(format!(
            "expected 1 pending crashed receipt, got {}",
            pending.len()
        ));
    }
    Ok("srx-oracle self-test OK: schema=strict budget=enforced crash_recovery=pass".to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        [] | ["--help" | "-h"] => {
            println!("srx-oracle - Blind holdout oracle barrier for Sharbh");
            println!();
            println!("USAGE:");
            println!("  srx-oracle --self-test");
            println!("  srx-oracle --help");
            println!("  srx-oracle --version");
            ExitCode::SUCCESS
        }
        ["--version" | "-V"] => {
            println!("srx-oracle {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--self-test"] => match run_self_test() {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("ERROR: invalid arguments: {}", args.join(" "));
            ExitCode::FAILURE
        }
    }
}
