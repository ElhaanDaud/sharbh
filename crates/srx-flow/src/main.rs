use srx_flow::fragment::fold_changelog_fragments;
use srx_flow::guard::{
    check_commit_env, check_pre_push, check_ref_transaction, eval_hook_guard, format_guard_output,
    run_doctor,
};
use srx_flow::queue::{
    check_dependency_lane, enqueue, promote_manifest, status_summary, step_queue,
};
use srx_flow::worktree::{cleanup_worktree, list_worktrees, start_worktree, sweep_worktrees};
use std::env;
use std::io::{self, Read as _};
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!("srx-flow — Coordinate persistent worktrees, Refinery queue, and commit checks.");
    println!();
    println!("Usage:");
    println!("  srx-flow start <slug> [--base <ref>] [--branch] [--owner <id>] [--repo <path>]");
    println!("  srx-flow list [--repo <path>]");
    println!("  srx-flow cleanup <slug> [--archive-ghost] [--force] [--repo <path>]");
    println!("  srx-flow sweep [--max-age-hours <n>] [--base <ref>] [--repo <path>]");
    println!("  srx-flow enqueue <slug> [--target <ref>] [--repo <path>]");
    println!("  srx-flow status [--max-batch <n>] [--repo <path>]");
    println!(
        "  srx-flow step [--max-batch <n>] [--max-bisect-depth <n>] [--verify-cmd <cmd>] [--dry-run] [--repo <path>]"
    );
    println!("  srx-flow fold-changelog [--dry-run] [--repo <path>]");
    println!("  srx-flow check-deps [--base <ref>] [--require-deny] [--repo <path>]");
    println!("  srx-flow promote [--json] [--repo <path>]");
    println!(
        "  srx-flow hook-guard [--runtime antigravity|generic] [--target <path>] [--session <id>] [--guard-primary] [--repo <path>]"
    );
    println!("  srx-flow check-commit [--require-worktree] [--repo <path>]");
    println!("  srx-flow check-push [--repo <path>]");
    println!("  srx-flow check-ref-tx <prepared|committed|aborted>");
    println!("  srx-flow doctor [--repo <path>]");
}

fn default_repo() -> Result<PathBuf, String> {
    env::current_dir().map_err(|e| format!("failed to read current directory: {e}"))
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value after {flag}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        print_help();
        return ExitCode::FAILURE;
    };
    let rest = &args[1..];
    match dispatch(cmd, rest) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(cmd: &str, args: &[String]) -> Result<ExitCode, String> {
    match cmd {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" => {
            println!("srx-flow {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "start" => {
            let mut repo = default_repo()?;
            let mut slug: Option<String> = None;
            let mut base = "origin/main".to_owned();
            let mut branch_mode = false;
            let mut owner: Option<String> = None;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--base" => base = next_val(args, &mut i, "--base")?.to_owned(),
                    "--branch" => branch_mode = true,
                    "--owner" => owner = Some(next_val(args, &mut i, "--owner")?.to_owned()),
                    other if other.starts_with("--") => {
                        return Err(format!("unknown argument: {other}"));
                    }
                    pos => slug = Some(pos.to_owned()),
                }
                i += 1;
            }
            let s = slug.ok_or_else(|| "missing <slug>".to_owned())?;
            let path = start_worktree(&repo, &s, &base, branch_mode, owner.as_deref())?;
            println!("{}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        "list" => {
            let mut repo = default_repo()?;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            for wt in list_worktrees(&repo)? {
                let state = if wt.dirty { "dirty" } else { "clean" };
                let slug = wt.slug.as_deref().unwrap_or("-");
                let owner = wt.owner.as_deref().unwrap_or("-");
                println!(
                    "{} | {} | {} | {} | owner={} | {}",
                    wt.path.display(),
                    wt.branch,
                    &wt.head_oid[..wt.head_oid.len().min(10)],
                    state,
                    owner,
                    slug
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "cleanup" => {
            let mut repo = default_repo()?;
            let mut slug: Option<String> = None;
            let mut force = false;
            let mut archive_ghost = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--force" => force = true,
                    "--archive-ghost" => archive_ghost = true,
                    other if other.starts_with("--") => {
                        return Err(format!("unknown argument: {other}"));
                    }
                    pos => slug = Some(pos.to_owned()),
                }
                i += 1;
            }
            let s = slug.ok_or_else(|| "missing <slug>".to_owned())?;
            match cleanup_worktree(&repo, &s, force, archive_ghost)? {
                Some(ghost) => println!("OK: archived {ghost} and removed worktree {s}"),
                None => println!("OK: removed worktree {s}"),
            }
            Ok(ExitCode::SUCCESS)
        }
        "sweep" => {
            let mut repo = default_repo()?;
            let mut max_age_hours = 72u64;
            let mut base = "origin/main".to_owned();
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--base" => base = next_val(args, &mut i, "--base")?.to_owned(),
                    "--max-age-hours" => {
                        let raw = next_val(args, &mut i, "--max-age-hours")?;
                        max_age_hours = raw
                            .parse::<u64>()
                            .map_err(|_| format!("invalid --max-age-hours: {raw}"))?;
                    }
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            let removed = sweep_worktrees(&repo, max_age_hours, &base)?;
            println!("OK: swept {} worktree(s)", removed.len());
            Ok(ExitCode::SUCCESS)
        }
        "enqueue" => {
            let mut repo = default_repo()?;
            let mut slug: Option<String> = None;
            let mut target = "origin/main".to_owned();
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--target" => target = next_val(args, &mut i, "--target")?.to_owned(),
                    other if other.starts_with("--") => {
                        return Err(format!("unknown argument: {other}"));
                    }
                    pos => slug = Some(pos.to_owned()),
                }
                i += 1;
            }
            let s = slug.ok_or_else(|| "missing <slug>".to_owned())?;
            let row = enqueue(&repo, &s, &target)?;
            println!(
                "OK: queued #{} slug={} head={} target={}",
                row.queue_id,
                row.slug,
                &row.head_oid[..row.head_oid.len().min(10)],
                row.target_branch
            );
            Ok(ExitCode::SUCCESS)
        }
        "status" => {
            let mut repo = default_repo()?;
            let mut max_batch = 1usize;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--max-batch" => {
                        let raw = next_val(args, &mut i, "--max-batch")?;
                        max_batch = raw
                            .parse::<usize>()
                            .map_err(|_| format!("invalid --max-batch: {raw}"))?;
                    }
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            println!("{}", status_summary(&repo, max_batch)?);
            Ok(ExitCode::SUCCESS)
        }
        "step" => {
            let mut repo = default_repo()?;
            let mut max_batch = 1usize;
            let mut max_bisect_depth = 4u8;
            let mut verify_cmd: Option<String> = None;
            let mut dry_run = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--max-batch" => {
                        let raw = next_val(args, &mut i, "--max-batch")?;
                        max_batch = raw
                            .parse::<usize>()
                            .map_err(|_| format!("invalid --max-batch: {raw}"))?;
                    }
                    "--max-bisect-depth" => {
                        let raw = next_val(args, &mut i, "--max-bisect-depth")?;
                        max_bisect_depth = raw
                            .parse::<u8>()
                            .map_err(|_| format!("invalid --max-bisect-depth: {raw}"))?;
                    }
                    "--verify-cmd" => {
                        verify_cmd = Some(next_val(args, &mut i, "--verify-cmd")?.to_owned());
                    }
                    "--dry-run" => dry_run = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            let report = step_queue(
                &repo,
                max_batch,
                max_bisect_depth,
                dry_run,
                verify_cmd.as_deref(),
            )?;
            println!(
                "OK: batch={} claimed={} landed={} rejected={} conflicts={} attribution={} dry_run={} advanced_to={}",
                report.batch_id,
                report.claimed.len(),
                report.landed.len(),
                report.rejected.len(),
                report.conflicts.len(),
                report.attribution,
                report.dry_run,
                report.advanced_to.as_deref().unwrap_or("-")
            );
            Ok(ExitCode::SUCCESS)
        }
        "fold-changelog" => {
            let mut repo = default_repo()?;
            let mut dry_run = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--dry-run" => dry_run = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            let report = fold_changelog_fragments(&repo, dry_run)?;
            println!(
                "OK: fragments_folded={} bullets_added={} files_removed={} dry_run={dry_run}",
                report.fragments_folded, report.bullets_added, report.files_removed
            );
            Ok(ExitCode::SUCCESS)
        }
        "check-deps" => {
            let mut repo = default_repo()?;
            let mut base = "origin/main".to_owned();
            let mut require_deny = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--base" => base = next_val(args, &mut i, "--base")?.to_owned(),
                    "--require-deny" => require_deny = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            match check_dependency_lane(&repo, &base, require_deny) {
                Ok(msg) => {
                    println!("OK: {msg}");
                    Ok(ExitCode::SUCCESS)
                }
                Err(attr) => Err(format!("dependency check failed ({attr})")),
            }
        }
        "promote" => {
            let mut repo = default_repo()?;
            let mut json = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--json" => json = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            println!("{}", promote_manifest(&repo, json)?);
            Ok(ExitCode::SUCCESS)
        }
        "hook-guard" => {
            let mut repo = default_repo()?;
            let mut runtime = "antigravity".to_owned();
            let mut target: Option<PathBuf> = None;
            let mut session: Option<String> = None;
            let mut guard_primary = env::var("SRX_FLOW_GUARD").ok().as_deref() == Some("1");
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--runtime" => runtime = next_val(args, &mut i, "--runtime")?.to_owned(),
                    "--target" => target = Some(PathBuf::from(next_val(args, &mut i, "--target")?)),
                    "--session" => session = Some(next_val(args, &mut i, "--session")?.to_owned()),
                    "--guard-primary" => guard_primary = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            let decision =
                eval_hook_guard(&repo, target.as_deref(), session.as_deref(), guard_primary);
            let (code, output) = format_guard_output(&runtime, &decision);
            if !output.is_empty() {
                if code == 0 {
                    println!("{output}");
                } else {
                    eprintln!("{output}");
                }
            }
            if code == 0 {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(code as u8))
            }
        }
        "check-commit" => {
            let mut repo = default_repo()?;
            let mut require_worktree = false;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    "--require-worktree" => require_worktree = true,
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            check_commit_env(&repo, require_worktree)?;
            println!("OK: commit environment clean");
            Ok(ExitCode::SUCCESS)
        }
        "check-push" => {
            let mut repo = default_repo()?;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            let mut stdin_text = String::new();
            io::stdin()
                .read_to_string(&mut stdin_text)
                .map_err(|e| format!("failed to read stdin: {e}"))?;
            check_pre_push(&repo, &stdin_text)?;
            Ok(ExitCode::SUCCESS)
        }
        "check-ref-tx" => {
            let phase = args.first().ok_or_else(|| {
                "missing phase argument: prepared, committed, or aborted".to_owned()
            })?;
            if args.len() > 1 {
                return Err(format!("unknown argument: {}", args[1]));
            }
            let mut stdin_text = String::new();
            io::stdin()
                .read_to_string(&mut stdin_text)
                .map_err(|e| format!("failed to read stdin: {e}"))?;
            check_ref_transaction(phase, &stdin_text)?;
            Ok(ExitCode::SUCCESS)
        }
        "doctor" => {
            let mut repo = default_repo()?;
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
                    other => return Err(format!("unknown argument: {other}")),
                }
                i += 1;
            }
            println!("{}", run_doctor(&repo));
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("unknown subcommand: {other}")),
    }
}
