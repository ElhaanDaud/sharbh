#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-agent` CLI binary for prompt-budget inspection and `ACP` dry-run checks.

use srx_agent::{
    AgentLoopConfig, AgentLoopRunner, AgentTurnEvent, MINIMAL_HELLO_TAX_TOKENS, PromptAssembler,
    PromptBudget,
};
use srx_llm::{CancelToken, LoopbackProxyTransport, WireProtocol};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!("srx-agent - Pure-Rust agent runtime utility");
    println!();
    println!("USAGE:");
    println!("  srx-agent check");
    println!("  srx-agent prompt-budget [--json]");
    println!(
        "  srx-agent run --workspace <dir> --port <p> --model <m> --prompt <text> [--host 127.0.0.1] [--protocol openai|anthropic|srx] [--max-turns 8] [--json]"
    );
    println!("  srx-agent acp serve --dry-run");
    println!("  srx-agent --help");
    println!("  srx-agent --version");
}

fn parse_flag<'a>(args: &'a [String], flag: &str) -> Result<Option<&'a str>, String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            let Some(val) = args.get(i + 1) else {
                return Err(format!("missing value for {flag}"));
            };
            return Ok(Some(val.as_str()));
        }
        if let Some(val) = args[i].strip_prefix(&format!("{flag}=")) {
            return Ok(Some(val));
        }
        i += 1;
    }
    Ok(None)
}

async fn run_agent_cli(args: &[String], as_json: bool) -> Result<(), String> {
    let workspace = PathBuf::from(parse_flag(args, "--workspace")?.unwrap_or("."));
    let host = parse_flag(args, "--host")?.unwrap_or("127.0.0.1");
    let port_raw =
        parse_flag(args, "--port")?.ok_or_else(|| "missing required --port".to_owned())?;
    let port: u16 = port_raw
        .parse()
        .map_err(|_| format!("invalid --port '{port_raw}'"))?;
    let model = parse_flag(args, "--model")?
        .ok_or_else(|| "missing required --model".to_owned())?
        .to_owned();
    let prompt = parse_flag(args, "--prompt")?
        .ok_or_else(|| "missing required --prompt".to_owned())?
        .to_owned();
    let proto_raw = parse_flag(args, "--protocol")?.unwrap_or("openai");
    let protocol = WireProtocol::parse_slug(proto_raw)
        .ok_or_else(|| format!("unknown --protocol '{proto_raw}'"))?;
    let max_turns: u32 = parse_flag(args, "--max-turns")?
        .unwrap_or("8")
        .parse()
        .map_err(|_| "invalid --max-turns".to_owned())?;

    let transport = LoopbackProxyTransport::new(host, port)
        .map_err(|e| e.to_string())?
        .with_protocol(protocol);
    let mut cfg = AgentLoopConfig::for_workspace(workspace, model);
    cfg.max_turns = max_turns;
    let mut runner = AgentLoopRunner::new(transport, cfg).map_err(|e| e.to_string())?;
    let outcome = runner
        .run_prompt(&prompt, CancelToken::new(), |ev| {
            if !as_json && let AgentTurnEvent::AssistantDelta { text, .. } = ev {
                print!("{text}");
            }
        })
        .await
        .map_err(|e| e.to_string())?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string(&outcome).map_err(|e| e.to_string())?
        );
    } else {
        println!();
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("--help");
    let rest = if args.len() > 1 { &args[1..] } else { &[] };
    let as_json = rest.iter().any(|a| a == "--json");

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
        "run" => match run_agent_cli(rest, as_json).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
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
