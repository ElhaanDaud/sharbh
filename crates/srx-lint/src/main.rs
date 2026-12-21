#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI binary for `srx-lint` (ASD-STE100 Issue 9 prose linter).

use srx_lint::{
    DefaultSteLinter, DictSourceOrigin, ExternalDictPolicy, LintSeverity, MAX_DOCUMENT_BYTES,
    SteGlossary, decode_hex_32, load_external_dict, load_glossary_file, read_bounded_regular_file,
    run_two_halves_self_test, to_sarif_json_with_sources,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

struct ParsedArgs {
    help: bool,
    version: bool,
    json: bool,
    sarif: bool,
    errors_only: bool,
    self_test: bool,
    glossary: Option<PathBuf>,
    dict_path: Option<PathBuf>,
    dict_sha256: Option<[u8; 32]>,
    files: Vec<String>,
}

fn print_help() {
    println!("srx-lint - Pure-Rust ASD-STE100 Issue 9 prose linter");
    println!();
    println!("USAGE:");
    println!(
        "  srx-lint [--json | --sarif] [--errors-only] [--glossary <path>] [--asd-dict-path <path>] [--asd-dict-sha256 <hex>] [--] <file>..."
    );
    println!("  srx-lint --self-test [--json]");
    println!("  srx-lint --help");
    println!("  srx-lint --version");
}

fn parse_args(raw: &[String]) -> Result<ParsedArgs, String> {
    let mut parsed = ParsedArgs {
        help: false,
        version: false,
        json: false,
        sarif: false,
        errors_only: false,
        self_test: false,
        glossary: None,
        dict_path: None,
        dict_sha256: None,
        files: Vec::new(),
    };
    let mut end_of_flags = false;
    let mut i = 0usize;
    while i < raw.len() {
        let arg = &raw[i];
        if end_of_flags {
            parsed.files.push(arg.clone());
            i += 1;
            continue;
        }
        match arg.as_str() {
            "--" => end_of_flags = true,
            "-h" | "--help" => parsed.help = true,
            "-V" | "--version" => parsed.version = true,
            "--json" => parsed.json = true,
            "--sarif" => parsed.sarif = true,
            "--errors-only" => parsed.errors_only = true,
            "--self-test" => parsed.self_test = true,
            "--glossary" => {
                if parsed.glossary.is_some() {
                    return Err("duplicate flag: --glossary".to_owned());
                }
                let val = take_next_value(raw, &mut i, "--glossary")?;
                parsed.glossary = Some(PathBuf::from(val));
            }
            "--asd-dict-path" => {
                if parsed.dict_path.is_some() {
                    return Err("duplicate flag: --asd-dict-path".to_owned());
                }
                let val = take_next_value(raw, &mut i, "--asd-dict-path")?;
                parsed.dict_path = Some(PathBuf::from(val));
            }
            "--asd-dict-sha256" => {
                if parsed.dict_sha256.is_some() {
                    return Err("duplicate flag: --asd-dict-sha256".to_owned());
                }
                let val = take_next_value(raw, &mut i, "--asd-dict-sha256")?;
                parsed.dict_sha256 = Some(
                    decode_hex_32(val)
                        .ok_or_else(|| "--asd-dict-sha256 must be 64 hex characters".to_owned())?,
                );
            }
            other => {
                if let Some(val) = other.strip_prefix("--glossary=") {
                    if parsed.glossary.is_some() {
                        return Err("duplicate flag: --glossary".to_owned());
                    }
                    if val.is_empty() {
                        return Err("missing value for --glossary".to_owned());
                    }
                    parsed.glossary = Some(PathBuf::from(val));
                } else if let Some(val) = other.strip_prefix("--asd-dict-path=") {
                    if parsed.dict_path.is_some() {
                        return Err("duplicate flag: --asd-dict-path".to_owned());
                    }
                    if val.is_empty() {
                        return Err("missing value for --asd-dict-path".to_owned());
                    }
                    parsed.dict_path = Some(PathBuf::from(val));
                } else if let Some(val) = other.strip_prefix("--asd-dict-sha256=") {
                    if parsed.dict_sha256.is_some() {
                        return Err("duplicate flag: --asd-dict-sha256".to_owned());
                    }
                    if val.is_empty() {
                        return Err("missing value for --asd-dict-sha256".to_owned());
                    }
                    parsed.dict_sha256 =
                        Some(decode_hex_32(val).ok_or_else(|| {
                            "--asd-dict-sha256 must be 64 hex characters".to_owned()
                        })?);
                } else if other.starts_with('-') {
                    return Err(format!("unknown flag: {other}"));
                } else {
                    parsed.files.push(other.to_owned());
                }
            }
        }
        i += 1;
    }

    if !parsed.help && !parsed.version {
        if parsed.json && parsed.sarif {
            return Err("Do not combine --json and --sarif.".to_owned());
        }
        if parsed.self_test && parsed.sarif {
            return Err("Do not combine --self-test and --sarif.".to_owned());
        }
        if parsed.self_test
            && (!parsed.files.is_empty()
                || parsed.errors_only
                || parsed.glossary.is_some()
                || parsed.dict_path.is_some()
                || parsed.dict_sha256.is_some())
        {
            return Err("--self-test accepts only --json.".to_owned());
        }
        if parsed.dict_sha256.is_some() && parsed.dict_path.is_none() {
            return Err("--asd-dict-sha256 requires --asd-dict-path".to_owned());
        }
        if !parsed.self_test && parsed.files.is_empty() {
            return Err("provide at least one input file or --self-test".to_owned());
        }
    }

    Ok(parsed)
}

fn take_next_value<'a>(raw: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, String> {
    let Some(val) = raw.get(*idx + 1) else {
        return Err(format!("missing value for {flag}"));
    };
    if val.is_empty() {
        return Err(format!("missing value for {flag}"));
    }
    *idx += 1;
    Ok(val.as_str())
}

fn main() -> ExitCode {
    let mut raw = Vec::new();
    for os in std::env::args_os().skip(1) {
        match os.into_string() {
            Ok(s) => raw.push(s),
            Err(_) => {
                eprintln!("ERROR: command arguments must be valid UTF-8");
                return ExitCode::from(2);
            }
        }
    }
    let args = match parse_args(&raw) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            return ExitCode::from(2);
        }
    };

    if args.help {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.version {
        println!("srx-lint {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let linter = DefaultSteLinter::default();

    if args.self_test {
        let report = match run_two_halves_self_test(&linter) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::from(2);
            }
        };
        if args.json {
            match serde_json::to_string_pretty(&report) {
                Ok(s) => println!("{s}"),
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    return ExitCode::from(2);
                }
            }
        } else {
            for r in &report.rules {
                println!(
                    "{}: planted={} clean={} offsets={} passed={}",
                    r.rule_id,
                    r.planted_positive_caught,
                    r.clean_twin_passed,
                    r.offsets_exact,
                    r.passed
                );
            }
            if let Some(code) = &report.inert_code {
                println!("status=fail code={code}");
            } else {
                println!("status=ok rules={}", report.rules.len());
            }
        }
        return if report.passed {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    let glossary = match args.glossary {
        Some(path) => match load_glossary_file(&path) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::from(2);
            }
        },
        None => SteGlossary::default(),
    };

    let ext_dict = ExternalDictPolicy {
        source_origin: if args.dict_path.is_some() {
            DictSourceOrigin::CliFlag
        } else {
            DictSourceOrigin::None
        },
        dict_path: args.dict_path,
        expected_sha256: args.dict_sha256,
    };

    // Load and verify the external dictionary once per run before file checks.
    let loaded_dict = match load_external_dict(&ext_dict) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("ERROR: {e}");
            return ExitCode::from(2);
        }
    };

    let mut all_diags = Vec::new();
    let mut source_bufs: Vec<(String, String)> = Vec::new();
    let mut seen_files = std::collections::BTreeSet::new();
    for file in &args.files {
        if !seen_files.insert(file.as_str()) {
            continue;
        }
        let bytes = match read_bounded_regular_file(Path::new(file), MAX_DOCUMENT_BYTES) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("ERROR: failed to read {file}: {e}");
                return ExitCode::from(2);
            }
        };
        let content = match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("ERROR: failed to read {file}: file is not valid UTF-8");
                return ExitCode::from(2);
            }
        };
        match linter.lint_document_with_loaded_dict(file, &content, &glossary, loaded_dict.as_ref())
        {
            Ok(mut diags) => all_diags.append(&mut diags),
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::from(2);
            }
        }
        if args.sarif {
            source_bufs.push((file.clone(), content));
        }
    }

    if args.errors_only {
        all_diags.retain(|d| d.severity == LintSeverity::Error);
    }
    all_diags.sort_by(|a, b| {
        a.rel_path
            .cmp(&b.rel_path)
            .then_with(|| a.start.0.cmp(&b.start.0))
            .then_with(|| a.end.0.cmp(&b.end.0))
            .then_with(|| a.rule_id.cmp(&b.rule_id))
            .then_with(|| a.message.cmp(&b.message))
    });

    if args.sarif {
        let sources: BTreeMap<String, &str> = source_bufs
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str()))
            .collect();
        match to_sarif_json_with_sources(&all_diags, &sources) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::from(2);
            }
        }
    } else if args.json {
        match serde_json::to_string_pretty(&all_diags) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("ERROR: {e}");
                return ExitCode::from(2);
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
        ExitCode::from(1)
    }
}
