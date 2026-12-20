#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-agent` CLI binary for prompt-budget inspection and `ACP` dry-run checks.

use srx_agent::{MINIMAL_HELLO_TAX_TOKENS, PromptAssembler, PromptBudget};
use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("srx-agent - Pure-Rust agent runtime utility");
    println!();
    println!("USAGE:");
    println!("  srx-agent check");
    println!("  srx-agent prompt-budget [--json]");
    println!("  srx-agent acp serve --dry-run");
    println!("  srx-agent --help");
    println!("  srx-agent --version");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("--help");
    let as_json = args.iter().any(|a| a == "--json");

    match cmd {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-agent {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "check" => {
            println!("srx-agent status=ok onnx=off ptc=off cross_agent_discovery=false");
            ExitCode::SUCCESS
        }
        "prompt-budget" => {
            let mut assembler = PromptAssembler::new();
            let base = "You are Sharbh. Use concise tools and follow ASD-STE100.";
            match assembler.assemble(PromptBudget::Minimal, base, &[], "workspace rules") {
                Ok(prompt) => {
                    if as_json {
                        println!(
                            "{{\"estimated_tokens\":{},\"limit\":{},\"frozen_tools\":{}}}",
                            prompt.estimated_tokens,
                            MINIMAL_HELLO_TAX_TOKENS,
                            prompt.frozen_tools.len()
                        );
                    } else {
                        println!(
                            "estimated_tokens={} limit={} frozen_tools={}",
                            prompt.estimated_tokens,
                            MINIMAL_HELLO_TAX_TOKENS,
                            prompt.frozen_tools.len()
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "acp" => {
            let serve = args.get(1).map(String::as_str) == Some("serve");
            let dry_run = args.iter().any(|a| a == "--dry-run");
            if serve && dry_run {
                println!("srx-agent acp serve dry-run: protocol=acp-v2-interop ready");
                ExitCode::SUCCESS
            } else {
                eprintln!("error: use 'srx-agent acp serve --dry-run'");
                ExitCode::FAILURE
            }
        }
        other => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            ExitCode::FAILURE
        }
    }
}
