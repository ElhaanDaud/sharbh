#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-llm` CLI binary for catalog inspection, route previews, and loopback probes.

use srx_llm::{
    AccountHandle, BlobDigest, CacheRetention, CancelToken, FallbackLadder, GrammarConstraint,
    LlmRequest, LlmTransport, LocalEndpointProbe, LoopbackProxyTransport, ModelCatalog,
    ModelIntent, StaticModelCatalog, WireProtocol,
};
use srx_proto::{ContentDigest, EgressTier, IdempotencyKey, SessionId};
use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("srx-llm - Airgap-safe LLM router");
    println!();
    println!("USAGE:");
    println!("  srx-llm catalog [--json]");
    println!("  srx-llm probe [--json]");
    println!(
        "  srx-llm route [--intent <quick|standard|deep|verify|local-private>] [--egress <airgap|lan|internet>] [--author-family <family>] [--json]"
    );
    println!(
        "  srx-llm chat --host 127.0.0.1 --port <p> --model <m> --prompt <text> [--protocol openai|anthropic|srx] [--stream] [--json]"
    );
    println!("  srx-llm status [--json]");
    println!("  srx-llm --help");
    println!("  srx-llm --version");
}

fn parse_intent(raw: &str) -> Option<ModelIntent> {
    match raw.to_ascii_lowercase().as_str() {
        "quick" => Some(ModelIntent::Quick),
        "standard" => Some(ModelIntent::Standard),
        "deep" => Some(ModelIntent::Deep),
        "verify" => Some(ModelIntent::Verify),
        "local-private" | "local_private" | "local" => Some(ModelIntent::LocalPrivate),
        _ => None,
    }
}

fn parse_egress(raw: &str) -> Option<EgressTier> {
    match raw.to_ascii_lowercase().as_str() {
        "airgap" | "airgap-local" | "airgap_local" => Some(EgressTier::AirgapLocal),
        "lan" | "lan-only" | "lan_only" | "lan-vpn-mesh" | "lan_vpn_mesh" => {
            Some(EgressTier::LanVpnMesh)
        }
        "internet" | "public" | "internet-relay" | "internet_relay" => {
            Some(EgressTier::InternetRelay)
        }
        _ => None,
    }
}

struct RouteArgs<'a> {
    intent: Option<&'a str>,
    egress: Option<&'a str>,
    author_family: Option<&'a str>,
    as_json: bool,
}

fn parse_route_args(args: &[String]) -> Result<RouteArgs<'_>, String> {
    let mut out = RouteArgs {
        intent: None,
        egress: None,
        author_family: None,
        as_json: false,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let (flag, inline_val) = if let Some((k, v)) = arg.split_once('=') {
            (k, Some(v))
        } else {
            (arg, None)
        };
        match flag {
            "--json" if inline_val.is_none() => out.as_json = true,
            "--intent" | "--egress" | "--author-family" => {
                let val = if let Some(v) = inline_val {
                    if v.is_empty() {
                        return Err(format!("missing value for {flag}"));
                    }
                    v
                } else {
                    i += 1;
                    let Some(next) = args.get(i) else {
                        return Err(format!("missing value for {flag}"));
                    };
                    if next.starts_with('-') {
                        return Err(format!("missing value for {flag}"));
                    }
                    next.as_str()
                };
                let slot = match flag {
                    "--intent" => &mut out.intent,
                    "--egress" => &mut out.egress,
                    "--author-family" => &mut out.author_family,
                    _ => return Err(format!("unknown flag '{flag}'")),
                };
                if slot.is_some() {
                    return Err(format!("duplicate flag '{flag}'"));
                }
                *slot = Some(val);
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    Ok(out)
}

fn parse_flag_val<'a>(args: &'a [String], flag: &str) -> Result<Option<&'a str>, String> {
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

async fn run_chat(args: &[String]) -> Result<(), String> {
    let host = parse_flag_val(args, "--host")?.unwrap_or("127.0.0.1");
    let port_raw =
        parse_flag_val(args, "--port")?.ok_or_else(|| "missing required --port".to_owned())?;
    let port: u16 = port_raw
        .parse()
        .map_err(|_| format!("invalid --port '{port_raw}'"))?;
    let model_id = parse_flag_val(args, "--model")?
        .ok_or_else(|| "missing required --model".to_owned())?
        .to_owned();
    let prompt = parse_flag_val(args, "--prompt")?
        .ok_or_else(|| "missing required --prompt".to_owned())?
        .to_owned();
    let proto_raw = parse_flag_val(args, "--protocol")?.unwrap_or("openai");
    let protocol = WireProtocol::parse_slug(proto_raw)
        .ok_or_else(|| format!("unknown --protocol '{proto_raw}'"))?;
    let stream = args.iter().any(|a| a == "--stream");
    let as_json = args.iter().any(|a| a == "--json");

    let transport = LoopbackProxyTransport::new(host, port)
        .map_err(|e| e.to_string())?
        .with_protocol(protocol);
    let req = LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([0u8; 32])),
        model_id,
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 1024,
        messages_json: prompt,
    };
    let account = AccountHandle("local-cli".to_owned());

    if stream {
        let mut streamed = String::new();
        let (chunks, usage) = transport
            .stream_with_callback(&account, req, CancelToken::new(), |c| {
                if !as_json && !c.text_delta.is_empty() {
                    print!("{}", c.text_delta);
                }
                streamed.push_str(&c.text_delta);
            })
            .await
            .map_err(|e| e.to_string())?;
        if as_json {
            println!(
                "{}",
                serde_json::json!({
                    "text": streamed,
                    "chunks": chunks.len(),
                    "usage": usage,
                })
            );
        } else {
            println!();
        }
    } else {
        let (text, usage) = transport
            .complete(&account, req)
            .await
            .map_err(|e| e.to_string())?;
        if as_json {
            println!(
                "{}",
                serde_json::json!({
                    "text": text,
                    "usage": usage,
                })
            );
        } else {
            println!("{text}");
        }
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
                println!("no local LLM engines found on loopback");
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
        "route" => {
            let parsed = match parse_route_args(rest) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let intent_raw = parsed.intent.unwrap_or("standard");
            let Some(intent) = parse_intent(intent_raw) else {
                eprintln!(
                    "error: unknown intent '{intent_raw}' (expected quick, standard, deep, verify, or local-private)"
                );
                return ExitCode::FAILURE;
            };
            let egress_raw = parsed.egress.unwrap_or("airgap");
            let Some(egress) = parse_egress(egress_raw) else {
                eprintln!(
                    "error: unknown egress tier '{egress_raw}' (expected airgap, lan, or internet)"
                );
                return ExitCode::FAILURE;
            };

            let ladder = FallbackLadder::default_ladder();
            let resolved = match ladder.resolve(intent, egress, parsed.author_family) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("error: {err}");
                    return ExitCode::FAILURE;
                }
            };

            if parsed.as_json {
                let value = serde_json::json!({
                    "intent": format!("{intent:?}"),
                    "egress": format!("{egress:?}"),
                    "author_family": parsed.author_family,
                    "candidates": resolved,
                });
                println!("{value}");
            } else {
                for candidate in resolved {
                    println!(
                        "{}/{} family={} local={}",
                        candidate.provider,
                        candidate.model_id,
                        candidate.family,
                        candidate.is_local
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "chat" => match run_chat(rest).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "status" => {
            let local_infer = cfg!(feature = "local-infer");
            let local_infer_str = if local_infer { "on" } else { "off" };
            if as_json {
                let value = serde_json::json!({
                    "mode": "no_auth",
                    "local_infer": local_infer_str,
                    "version": env!("CARGO_PKG_VERSION"),
                });
                println!("{value}");
            } else {
                println!("srx-llm mode=no_auth local_infer={local_infer_str}");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            ExitCode::FAILURE
        }
    }
}
