use crate::dispatch::{run_tool, run_tool_capture};
use std::env;
use std::fs;
use std::path::{Component, Path};
use std::process::Command;

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err(
            "Missing hook name. Use pre-commit, pre-push, or reference-transaction.".to_owned(),
        );
    };
    let rest = &args[1..];
    match sub {
        "pre-commit" => pre_commit(repo_root),
        "pre-push" => pre_push(repo_root),
        "reference-transaction" => reference_transaction(repo_root, rest),
        other => Err(format!(
            "Unknown hook '{other}'. Use pre-commit, pre-push, or reference-transaction."
        )),
    }
}

pub fn install_hooks(repo_root: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .args(["config", "core.hooksPath", ".githooks"])
        .current_dir(repo_root)
        .status()
        .map_err(|e| format!("Failed to run git config: {e}"))?;
    if !status.success() {
        return Err("git config core.hooksPath .githooks failed.".to_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["pre-commit", "pre-push", "reference-transaction"] {
            let path = repo_root.join(".githooks").join(name);
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.file_type().is_symlink() => {
                    return Err(format!("Refusing to chmod symlink hook {}", path.display()));
                }
                Ok(meta) if meta.file_type().is_file() => {
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                        .map_err(|e| format!("Cannot chmod 0755 {}: {e}", path.display()))?;
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("Cannot stat {}: {e}", path.display())),
            }
        }
    }
    println!("OK: Configured core.hooksPath=.githooks");
    Ok(())
}

fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn is_safe_staged_rel_path(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('-')
        && !rel.chars().any(|c| c.is_control() || is_bidi_control(c))
        && Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

fn pre_commit(repo_root: &Path) -> Result<(), String> {
    run_tool(
        repo_root,
        "srx-flow",
        "crates/srx-flow",
        &["check-commit".to_owned()],
    )?;
    run_tool(
        repo_root,
        "srx-flow",
        "crates/srx-flow",
        &["agents".to_owned(), "check".to_owned()],
    )?;

    if env::var("SRX_WORKER").ok().as_deref() == Some("1") {
        println!(
            "srx-flow: worker mode skips global docs sync; Refinery runs docs sync once per batch."
        );
        return Ok(());
    }

    let modified = run_tool_capture(
        repo_root,
        "srx-docgen",
        "crates/srx-docgen",
        &["sync".to_owned()],
    )?;
    let files: Vec<&str> = modified
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if !files.is_empty() {
        println!("srx-docgen: updated synced documentation files:");
        for rel in files {
            if !is_safe_staged_rel_path(rel) {
                return Err(format!("Refusing to stage unsafe path '{rel}'."));
            }
            println!("  - {rel}");
            let status = Command::new("git")
                .args(["add", "--", rel])
                .current_dir(repo_root)
                .status()
                .map_err(|e| format!("Failed to stage {rel}: {e}"))?;
            if !status.success() {
                return Err(format!("git add failed for {rel}."));
            }
        }
    }

    run_tool(
        repo_root,
        "srx-docgen",
        "crates/srx-docgen",
        &["check".to_owned()],
    )?;

    if repo_root.join("crates/srx-research/Cargo.toml").is_file()
        && repo_root.join("research/catalog.yaml").is_file()
    {
        run_tool(
            repo_root,
            "srx-research",
            "crates/srx-research",
            &["check".to_owned(), "--strict".to_owned()],
        )?;
        run_tool(
            repo_root,
            "srx-research",
            "crates/srx-research",
            &["audit-citations".to_owned()],
        )?;
        run_tool(
            repo_root,
            "srx-research",
            "crates/srx-research",
            &["audit-coverage".to_owned(), "--strict".to_owned()],
        )?;
    }

    if repo_root.join("plan").is_dir() {
        crate::backlog::check_repo(repo_root)?;
    }
    Ok(())
}

fn pre_push(repo_root: &Path) -> Result<(), String> {
    let repo_arg = repo_root.to_string_lossy().into_owned();
    run_tool(
        repo_root,
        "srx-flow",
        "crates/srx-flow",
        &["check-push".to_owned(), "--repo".to_owned(), repo_arg],
    )
}

fn reference_transaction(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let phase = args.first().map(String::as_str).unwrap_or("");
    if phase != "prepared" {
        return Ok(());
    }
    run_tool(
        repo_root,
        "srx-flow",
        "crates/srx-flow",
        &["check-ref-tx".to_owned(), phase.to_owned()],
    )
}
