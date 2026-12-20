#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-verify` disposable worker CLI supporting `--help`, `--version`, and `--self-test`.

use srx_lint::SteGlossary;
use srx_proto::Disposition;
use srx_verify::{
    AssertionBalanceGate, DiffScopeCeiling, FileAssertionDelta, SteLintBackend, VerifierBackend,
    evaluate_assertion_balance, evaluate_diff_scope,
};
use std::env;
use std::process::ExitCode;

fn run_self_test() -> Result<String, String> {
    let backend = SteLintBackend::new(SteGlossary::default());
    let liveness = backend.run_liveness().map_err(|e| e.to_string())?;
    if !liveness.clean_twin_passed || !liveness.planted_positive_caught {
        return Err("srx-lint two-halves liveness self-test failed".to_owned());
    }

    let ceiling = DiffScopeCeiling {
        max_files: 5,
        max_changed_lines: 100,
        forbidden_globs: vec!["**/*.env".to_owned()],
        protected_paths: vec![".git/config".to_owned()],
    };
    let verdict = evaluate_diff_scope(&ceiling, &["src/lib.rs".to_owned()], 12, 0);
    if verdict.disposition != Disposition::ShipEligible {
        return Err("diff scope self-test failed".to_owned());
    }

    let gate = AssertionBalanceGate {
        rule_pack_sha256: [0u8; 32],
        blocked_patterns: vec!["assert!(true)".to_owned()],
        enforce_per_file_floor: true,
    };
    let (_, disp, findings) = evaluate_assertion_balance(
        &gate,
        &[FileAssertionDelta {
            rel_path: "tests/sample.rs".to_owned(),
            before_assertions: 4,
            after_assertions: 4,
            blocked_hits: Vec::new(),
        }],
    );
    if disp != Disposition::ShipEligible || !findings.is_empty() {
        return Err("assertion balance self-test failed".to_owned());
    }
    Ok("srx-verify self-test OK: liveness=pass diff_scope=pass assertion_balance=pass".to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        [] | ["--help" | "-h"] => {
            println!("srx-verify - Risk-tiered verification worker for Sharbh");
            println!();
            println!("USAGE:");
            println!("  srx-verify --self-test");
            println!("  srx-verify --help");
            println!("  srx-verify --version");
            ExitCode::SUCCESS
        }
        ["--version" | "-V"] => {
            println!("srx-verify {}", env!("CARGO_PKG_VERSION"));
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
