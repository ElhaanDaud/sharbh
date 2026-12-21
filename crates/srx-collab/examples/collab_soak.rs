#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Bounded soak runner example invoked by `cargo xtask bench soak` (`t-v10-soak-rss-harness`).

use srx_collab::run_collab_soak_cycles;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cycles: u32 = 4;
    let mut dir_opt: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--cycles" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("ERROR: missing value for --cycles");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<u32>() {
                    Ok(v) => cycles = v,
                    Err(_) => {
                        eprintln!("ERROR: invalid --cycles value '{raw}'");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--dir" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("ERROR: missing value for --dir");
                    return ExitCode::FAILURE;
                };
                dir_opt = Some(PathBuf::from(raw));
                i += 2;
            }
            other => {
                eprintln!("ERROR: unknown flag '{other}'");
                return ExitCode::FAILURE;
            }
        }
    }

    let temp_fallback =
        std::env::temp_dir().join(format!("srx-collab-soak-{}", std::process::id()));
    let owned_temp = dir_opt.is_none();
    let work_dir = dir_opt.unwrap_or(temp_fallback);

    let res = run_collab_soak_cycles(cycles, &work_dir);
    if owned_temp {
        let _ = std::fs::remove_dir_all(&work_dir);
    }
    match res {
        Ok(stats) => {
            let ops = stats
                .crdt_ops_applied
                .saturating_add(stats.cob_ops_verified)
                .saturating_add(stats.compacted_snapshots);
            println!(
                "{{\"surface\":\"srx-collab\",\"cycles\":{},\"ops\":{ops},\"audit_rows\":{},\"passed\":true}}",
                stats.cycles, stats.audit_rows_verified
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
