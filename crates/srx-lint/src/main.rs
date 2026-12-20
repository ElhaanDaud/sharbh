#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI binary for `srx-lint` (ASD-STE100 Issue 9 prose linter).

use srx_lint::{
    DefaultSteLinter, DictSourceOrigin, ExternalDictPolicy, LintSeverity, SteGlossary, SteLinter,
    parse_glossary_toml,
};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("srx-lint - Pure-Rust ASD-STE100 Issue 9 prose linter");
        println!();
        println!("USAGE:");
        println!(
            "  srx-lint [--json] [--errors-only] [--glossary <path>] [--asd-dict-path <path>] [--asd-dict-sha256 <hex>] <file>..."
        );
        println!("  srx-lint --help");
        println!("  srx-lint --version");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-lint {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let json = args.iter().any(|a| a == "--json");
    let errors_only = args.iter().any(|a| a == "--errors-only");
    let glossary_path = parse_flag(&args, "--glossary").map(PathBuf::from);
    let dict_path = parse_flag(&args, "--asd-dict-path").map(PathBuf::from);
    let expected_sha256 = match parse_flag(&args, "--asd-dict-sha256") {
        Some(hex) => match decode_hex_32(&hex) {
            Some(d) => Some(d),
            None => {
                eprintln!("ERROR: --asd-dict-sha256 must be 64 hex characters.");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };

    let glossary = match glossary_path {
        Some(p) => match std::fs::read_to_string(&p) {
            Ok(raw) => match parse_glossary_toml(&raw) {
                Ok(g) => g,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    return ExitCode::FAILURE;
                }
            },
            Err(e) => {
                eprintln!("ERROR: failed to read glossary {}: {e}", p.display());
                return ExitCode::FAILURE;
            }
        },
        None => SteGlossary::default(),
    };

    let ext_dict = ExternalDictPolicy {
        source_origin: if dict_path.is_some() {
            DictSourceOrigin::CliFlag
        } else {
            DictSourceOrigin::None
        },
        dict_path,
        expected_sha256,
    };

    let files = collect_positional_files(&args);
    let linter = DefaultSteLinter::default();
    let mut all_diags = Vec::new();
    for file in files {
        let content = match std::fs::read_to_string(&file) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("ERROR: failed to read {file}: {e}");
                return ExitCode::FAILURE;
            }
        };
        match linter.lint_document(&file, &content, &glossary, &ext_dict) {
            Ok(mut diags) => all_diags.append(&mut diags),
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    if errors_only {
        all_diags.retain(|d| d.severity == LintSeverity::Error);
    }

    if json {
        match serde_json::to_string_pretty(&all_diags) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        for d in &all_diags {
            println!(
                "{}:{}:{} [{}] {}",
                d.rel_path, d.start.0, d.end.0, d.rule_id, d.message
            );
        }
    }

    if all_diags.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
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

fn collect_positional_files(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--glossary" | "--asd-dict-path" | "--asd-dict-sha256" => i += 2,
            "--json" | "--errors-only" => i += 1,
            other => {
                out.push(other.to_owned());
                i += 1;
            }
        }
    }
    out
}

fn decode_hex_32(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    let b = hex.as_bytes();
    for i in 0..32 {
        out[i] = (nibble(b[i * 2])? << 4) | nibble(b[i * 2 + 1])?;
    }
    Some(out)
}

const fn nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
