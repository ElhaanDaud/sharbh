use crate::dispatch::{run_tool, run_tool_capture};
use std::env;
use std::fs;
use std::path::{Component, Path};
use std::process::Command;

pub const HOOK_NAMES: &[&str] = &[
    "pre-commit",
    "commit-msg",
    "pre-push",
    "reference-transaction",
];

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err(
            "Missing hook name. Use pre-commit, commit-msg, pre-push, or reference-transaction."
                .to_owned(),
        );
    };
    let rest = &args[1..];
    match sub {
        "pre-commit" => pre_commit(repo_root),
        "commit-msg" => commit_msg(repo_root, rest),
        "pre-push" => pre_push(repo_root),
        "reference-transaction" => reference_transaction(repo_root, rest),
        other => Err(format!(
            "Unknown hook '{other}'. Use pre-commit, commit-msg, pre-push, or reference-transaction."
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
        for name in HOOK_NAMES {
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

fn validate_dco_message(text: &str) -> Result<(), String> {
    let mut has_valid_sob = false;
    for line in text.lines() {
        if line == "# ------------------------ >8 ------------------------" {
            break;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Signed-off-by:") {
            let value = rest.trim();
            if value.chars().any(|c| c.is_control() || is_bidi_control(c)) {
                return Err(
                    "Signed-off-by trailer contains control or Unicode BiDi characters.".to_owned(),
                );
            }
            if let Some((name, email_part)) = value.rsplit_once('<')
                && let Some(email) = email_part.strip_suffix('>')
            {
                let name = name.trim();
                let email = email.trim();
                if !name.is_empty() && email.contains('@') && !email.contains(' ') {
                    has_valid_sob = true;
                }
            }
        }
    }
    if !has_valid_sob {
        return Err(
            "Missing valid DCO 1.1 `Signed-off-by: Name <email>` trailer. Commit with `git commit -s`."
                .to_owned(),
        );
    }
    Ok(())
}

fn commit_msg(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(msg_path) = args.first() else {
        return Err("Missing commit message file path for commit-msg hook.".to_owned());
    };
    let path = if Path::new(msg_path).is_absolute() {
        Path::new(msg_path).to_path_buf()
    } else {
        repo_root.join(msg_path)
    };
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read commit message '{}': {e}", path.display()))?;
    validate_dco_message(&content)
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

#[cfg(test)]
mod tests {
    use super::validate_dco_message;

    #[test]
    fn dco_accepts_valid_and_noreply_trailers() {
        assert!(
            validate_dco_message("feat(core): demo\n\nSigned-off-by: Dev <dev@example.com>\n")
                .is_ok()
        );
        assert!(
            validate_dco_message(
                "fix(ci): demo\n\nSigned-off-by: Dev <123+dev@users.noreply.github.com>\n# comment\n"
            )
            .is_ok()
        );
    }

    #[test]
    fn dco_rejects_missing_commented_scissors_and_bidi() {
        assert!(validate_dco_message("feat: missing trailer\n").is_err());
        assert!(validate_dco_message("feat: x\n# Signed-off-by: Dev <dev@example.com>\n").is_err());
        assert!(
            validate_dco_message(
                "feat: x\n# ------------------------ >8 ------------------------\nSigned-off-by: Dev <dev@example.com>\n"
            )
            .is_err()
        );
        assert!(validate_dco_message("feat: x\n\nSigned-off-by: <dev@example.com>\n").is_err());
        assert!(validate_dco_message("feat: x\n\nSigned-off-by: Dev <invalid>\n").is_err());
        assert!(
            validate_dco_message("feat: x\n\nSigned-off-by: Dev\u{202E} <dev@example.com>\n")
                .is_err()
        );
    }
}
