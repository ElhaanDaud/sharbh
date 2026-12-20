use srx_docgen::scan::scan_repo;
use srx_docgen::{check_all, sync_repo};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!("srx-docgen — Synchronize and validate Sharbh documentation.");
    println!();
    println!("Usage:");
    println!("  srx-docgen sync [--repo <path>]   Update guarded sync blocks and Version headers.");
    println!(
        "  srx-docgen check [--repo <path>]  Validate sync blocks, headers, links, and rules."
    );
    println!("  srx-docgen stats [--repo <path>]  Print repository facts derived from disk.");
    println!("  srx-docgen --help                 Show this help text.");
    println!("  srx-docgen --version              Show tool version.");
}

fn parse_repo_arg(args: &[String]) -> Result<PathBuf, String> {
    let mut repo = env::current_dir().map_err(|e| format!("failed to read current dir: {e}"))?;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => {
                let Some(val) = args.get(i + 1) else {
                    return Err("missing path value after --repo".to_owned());
                };
                repo = PathBuf::from(val);
                i += 2;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(repo)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        print_help();
        return ExitCode::FAILURE;
    };

    match cmd.as_str() {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-docgen {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "sync" => {
            let repo = match parse_repo_arg(&args[1..]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match sync_repo(&repo) {
                Ok((_facts, modified)) => {
                    for path in modified {
                        println!("{path}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERROR: sync failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "check" => {
            let repo = match parse_repo_arg(&args[1..]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match check_all(&repo) {
                Ok((facts, violations)) => {
                    if violations.is_empty() {
                        println!(
                            "OK: version={} dossiers={} ({}/{}/{}/{}) crates={} ({}) specs={} adrs={} features={} ({} sub) papers={} scripts={}",
                            facts.version,
                            facts.dossiers.total,
                            facts.dossiers.supersede,
                            facts.dossiers.foundation,
                            facts.dossiers.interop,
                            facts.dossiers.disqualified,
                            facts.roadmap.total,
                            facts.roadmap.partition_label(),
                            facts.spec_count,
                            facts.adrs.len(),
                            facts.feature_doc_count,
                            facts.subsystem_spec_count,
                            facts.paper_count,
                            facts.scripts.len()
                        );
                        ExitCode::SUCCESS
                    } else {
                        for v in &violations {
                            eprintln!("{}:{} [{}] {}", v.file, v.line, v.code, v.message);
                        }
                        eprintln!("FAIL: {} documentation violation(s).", violations.len());
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: check failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "stats" => {
            let repo = match parse_repo_arg(&args[1..]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match scan_repo(&repo) {
                Ok(facts) => {
                    println!("version: {}", facts.version);
                    println!("workspace_members: {}", facts.workspace_members.join(", "));
                    println!(
                        "dossiers: {} (Supersede: {}, Foundation: {}, Interop: {}, Disqualified: {}, missing: {})",
                        facts.dossiers.total,
                        facts.dossiers.supersede,
                        facts.dossiers.foundation,
                        facts.dossiers.interop,
                        facts.dossiers.disqualified,
                        facts.dossiers.missing_verdict_paths.len()
                    );
                    println!(
                        "roadmap: {} ({}; self-host 0C: {})",
                        facts.roadmap.total,
                        facts.roadmap.partition_label(),
                        facts.roadmap.self_host_checkpoint
                    );
                    println!("specs: {}", facts.spec_count);
                    println!("adrs: {}", facts.adrs.len());
                    println!(
                        "features: {} ({} subsystem specs)",
                        facts.feature_doc_count, facts.subsystem_spec_count
                    );
                    println!(
                        "research: {} papers, {} topic briefs",
                        facts.paper_count, facts.topic_brief_count
                    );
                    println!("scripts: {}", facts.scripts.len());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERROR: stats failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("ERROR: unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}
