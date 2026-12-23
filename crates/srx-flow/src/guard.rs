use crate::lock::now_epoch_secs;
use crate::worktree::{git_output, primary_worktree_path, read_meta_field};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

pub const REQUIRED_SHARBH_EMAIL: &str = "sarvex.jatasra@gmail.com";

const IDENTITY_OVERRIDE_VARS: &[&str] = &["GIT_CONFIG_PARAMETERS"];

const IDENTITY_OVERRIDE_CONFIG_KEYS: &[&str] = &[
    "user.name",
    "user.email",
    "user.signingkey",
    "author.name",
    "author.email",
    "committer.name",
    "committer.email",
    "commit.gpgsign",
    "core.hookspath",
    "include.path",
];

/// Redact common API tokens, private keys, and credentials per K-INV-12.
pub fn redact_secrets(input: &str) -> String {
    const PREFIXES: &[(&str, &str)] = &[
        ("Bearer ", "Bearer [REDACTED]"),
        ("SRX-PQC-WRAP1:", "SRX-PQC-WRAP1:[REDACTED]"),
        ("SRX-PQC-SK1:", "SRX-PQC-SK1:[REDACTED]"),
        ("github_pat_", "github_pat_[REDACTED]"),
        ("glpat-", "glpat-[REDACTED]"),
        ("sk-proj-", "sk-proj-[REDACTED]"),
        ("sk-ant-", "sk-ant-[REDACTED]"),
        ("sk_live_", "sk_live_[REDACTED]"),
        ("rk_live_", "rk_live_[REDACTED]"),
        ("ghp_", "ghp_[REDACTED]"),
        ("gho_", "gho_[REDACTED]"),
        ("ghs_", "ghs_[REDACTED]"),
        ("ghu_", "ghu_[REDACTED]"),
        ("ghr_", "ghr_[REDACTED]"),
        ("npm_", "npm_[REDACTED]"),
        ("hf_", "hf_[REDACTED]"),
        ("AIza", "AIza[REDACTED]"),
        ("xoxb-", "xoxb-[REDACTED]"),
        ("xoxp-", "xoxp-[REDACTED]"),
        ("xoxa-", "xoxa-[REDACTED]"),
        ("xoxs-", "xoxs-[REDACTED]"),
        ("xoxe-", "xoxe-[REDACTED]"),
        ("AKIA", "AKIA[REDACTED]"),
        ("ASIA", "ASIA[REDACTED]"),
        ("sk-", "sk-[REDACTED]"),
    ];

    let mut pem_scrubbed = String::with_capacity(input.len());
    let mut cursor = input;
    while let Some(begin) = cursor.find("-----BEGIN ") {
        pem_scrubbed.push_str(&cursor[..begin]);
        let after_begin = &cursor[begin..];
        if let Some(end_head) = after_begin.find("PRIVATE KEY-----") {
            let body = &after_begin[end_head + "PRIVATE KEY-----".len()..];
            if let Some(end_marker) = body.find("-----END ")
                && let Some(end_tail) = body[end_marker..].find("-----")
                && let Some(final_dash) = body[end_marker + end_tail + 5..].find("-----")
            {
                pem_scrubbed.push_str("[REDACTED PRIVATE KEY]");
                cursor = &body[end_marker + end_tail + 5 + final_dash + 5..];
                continue;
            }
            pem_scrubbed.push_str("[REDACTED PRIVATE KEY]");
            cursor = "";
            break;
        }
        pem_scrubbed.push_str("-----BEGIN ");
        cursor = &after_begin["-----BEGIN ".len()..];
    }
    pem_scrubbed.push_str(cursor);
    let input = pem_scrubbed.as_str();

    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    let bytes = input.as_bytes();
    while i < input.len() {
        let rest = &input[i..];
        let at_boundary = i == 0
            || !matches!(
                bytes[i - 1],
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-'
            );
        let mut matched = false;
        if at_boundary {
            for &(prefix, replacement) in PREFIXES {
                if let Some(after) = rest.strip_prefix(prefix) {
                    let body_len = after
                        .char_indices()
                        .take_while(|&(_, c)| {
                            !c.is_whitespace()
                                && !matches!(c, '"' | '\'' | ',' | ';' | ')' | ']' | '}' | '&')
                        })
                        .map(|(idx, c)| idx + c.len_utf8())
                        .last()
                        .unwrap_or(0);
                    if body_len > 0 {
                        out.push_str(replacement);
                        i += prefix.len() + body_len;
                        matched = true;
                        break;
                    }
                }
            }
        }
        if !matched && let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Escape a UTF-8 string strictly for RFC-8259 JSON string literals.
pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardDecision {
    Allow,
    Deny { reason: String },
}

/// Evaluate best-effort PreToolUse checkout guard.
/// Never claims fail-closed Cedar security on BYO CLI harnesses.
pub fn eval_hook_guard(
    repo: &Path,
    target_path: Option<&Path>,
    session_id: Option<&str>,
    guard_primary: bool,
) -> GuardDecision {
    let Some(target) = target_path else {
        return GuardDecision::Allow;
    };
    let canonical_target = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());

    // 1. Check whether target lives inside another session's locked worktree.
    if let Some(wt_root) = find_worktree_meta_ancestor(&canonical_target)
        && let Some(owner) = read_meta_field(&wt_root, "owner")
    {
        let current = session_id.unwrap_or("");
        if !owner.is_empty() && owner != "unassigned" && !current.is_empty() && owner != current {
            return GuardDecision::Deny {
                reason: format!(
                    "Target {} belongs to active worktree owner '{owner}'. Create your own worktree with `cargo xtask flow start <slug>`.",
                    canonical_target.display()
                ),
            };
        }
    }

    // 2. Optionally guard direct writes to the primary main checkout.
    if guard_primary && let Ok(primary) = primary_worktree_path(repo) {
        let canonical_primary = std::fs::canonicalize(&primary).unwrap_or(primary);
        if canonical_target.starts_with(&canonical_primary)
            && !is_under_git_metadata(&canonical_target, &canonical_primary)
        {
            return GuardDecision::Deny {
                reason: format!(
                    "Direct writes to primary checkout {} are blocked while SRX_FLOW_GUARD=1. Use `cargo xtask flow start <slug>`.",
                    canonical_primary.display()
                ),
            };
        }
    }

    GuardDecision::Allow
}

pub fn format_guard_output(runtime: &str, decision: &GuardDecision) -> (i32, String) {
    match decision {
        GuardDecision::Allow => {
            if runtime == "antigravity" {
                (0, "{}".to_owned())
            } else {
                (0, String::new())
            }
        }
        GuardDecision::Deny { reason } => {
            if runtime == "antigravity" {
                let escaped = escape_json_str(reason);
                (
                    0,
                    format!("{{\"decision\":\"deny\",\"reason\":\"{escaped}\"}}"),
                )
            } else {
                (2, format!("DENY: {reason}"))
            }
        }
    }
}

/// Check env vars and identity for commits.
/// Explicitly allows XDG_CONFIG_HOME, GIT_CONFIG_NOSYSTEM, and GIT_CONFIG_GLOBAL
/// so desktop dotfiles, CI isolation, and srx-vcs subprocesses stay compatible.
pub fn check_commit_env_with<F>(
    repo: &Path,
    require_worktree: bool,
    get_env: F,
) -> Result<(), String>
where
    F: Fn(&str) -> Option<String>,
{
    for var in IDENTITY_OVERRIDE_VARS {
        if let Some(val) = get_env(var)
            && !val.trim().is_empty()
        {
            return Err(format!(
                "IDENTITY_OVERRIDE: unset {var} before committing. Use repo-local git config instead."
            ));
        }
    }

    // Fail closed when repo-local user.email is missing or empty.
    let repo_email = git_output(repo, &["config", "--get", "user.email"])
        .map(|s| s.trim().to_owned())
        .unwrap_or_default();
    if repo_email.is_empty() {
        return Err(
            "user.email is missing or empty. Run `git config user.email <your-email>`.".to_owned(),
        );
    }

    // Enforce founder email strictly when user.signingkey matches the founder entry in .srx/allowed_signers.
    let using_founder_key = is_using_founder_signing_key(repo);
    if using_founder_key && repo_email != REQUIRED_SHARBH_EMAIL {
        return Err(format!(
            "user.email is '{repo_email}'; expected '{REQUIRED_SHARBH_EMAIL}' for the founder signing key."
        ));
    }

    // Git exports GIT_AUTHOR_EMAIL / GIT_COMMITTER_EMAIL into pre-commit hooks from repo config.
    // Fail closed on whitespace-only values or spoofed overrides disagreeing with user.email.
    let expected_email = if using_founder_key {
        REQUIRED_SHARBH_EMAIL
    } else {
        repo_email.as_str()
    };
    for var in ["GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL", "EMAIL"] {
        if let Some(val) = get_env(var) {
            let trimmed = val.trim();
            if trimmed.is_empty() {
                return Err(format!(
                    "IDENTITY_OVERRIDE: {var} is empty or whitespace-only."
                ));
            }
            if trimmed != expected_email {
                return Err(format!(
                    "IDENTITY_OVERRIDE: {var} is '{trimmed}'; expected '{expected_email}'."
                ));
            }
        }
    }

    if let Some(count_raw) = get_env("GIT_CONFIG_COUNT") {
        let count = count_raw
            .trim()
            .parse::<usize>()
            .map_err(|_| "IDENTITY_OVERRIDE: invalid GIT_CONFIG_COUNT value.".to_owned())?;
        if count > 256 {
            return Err("IDENTITY_OVERRIDE: GIT_CONFIG_COUNT exceeds limit.".to_owned());
        }
        for i in 0..count {
            let key_var = format!("GIT_CONFIG_KEY_{i}");
            if let Some(key) = get_env(&key_var) {
                let lower = key.trim().to_ascii_lowercase();
                if IDENTITY_OVERRIDE_CONFIG_KEYS.contains(&lower.as_str())
                    || (lower.starts_with("includeif.") && lower.ends_with(".path"))
                {
                    return Err(format!(
                        "IDENTITY_OVERRIDE: {key_var} overrides '{key}'. Remove the override."
                    ));
                }
            }
        }
    }

    if require_worktree {
        let top = git_output(repo, &["rev-parse", "--show-toplevel"])?;
        let primary = primary_worktree_path(repo)?;
        let c_top = std::fs::canonicalize(PathBuf::from(top.trim()))
            .unwrap_or_else(|_| PathBuf::from(top.trim()));
        let c_pri = std::fs::canonicalize(&primary).unwrap_or(primary);
        if c_top == c_pri {
            return Err(
                "Direct commits in the primary checkout are blocked. Run `cargo xtask flow start <slug>`."
                    .to_owned(),
            );
        }
    }

    Ok(())
}

fn is_using_founder_signing_key(repo: &Path) -> bool {
    let Ok(signing_key) = git_output(repo, &["config", "--get", "user.signingkey"]) else {
        return false;
    };
    let key = signing_key.trim();
    if key.is_empty() {
        return false;
    }
    let signers_path = repo.join(".srx/allowed_signers");
    let Ok(signers) = std::fs::read_to_string(&signers_path) else {
        return false;
    };
    let key_payload = if let Some(b64) = key.split_whitespace().nth(1) {
        b64.to_owned()
    } else {
        let expanded = if let Some(rest) = key.strip_prefix("~/") {
            env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(rest))
                .unwrap_or_else(|| PathBuf::from(key))
        } else {
            PathBuf::from(key)
        };
        let pub_path = if expanded.extension().is_some_and(|e| e == "pub") {
            expanded
        } else {
            PathBuf::from(format!("{}.pub", expanded.display()))
        };
        let Ok(pub_text) = std::fs::read_to_string(&pub_path) else {
            return false;
        };
        let Some(b64) = pub_text.split_whitespace().nth(1) else {
            return false;
        };
        b64.to_owned()
    };
    signers.lines().any(|line| {
        let t = line.trim();
        !t.starts_with('#') && t.contains("sarvex@sharbh") && t.contains(&key_payload)
    })
}

pub fn check_commit_env(repo: &Path, require_worktree: bool) -> Result<(), String> {
    check_commit_env_with(repo, require_worktree, |k| env::var(k).ok())
}

fn is_zero_oid(oid: &str) -> bool {
    !oid.is_empty() && oid.bytes().all(|b| b == b'0')
}

/// Validate `pre-push` hook stdin lines against force-push and deletion on `refs/heads/main`.
pub fn check_pre_push(repo: &Path, stdin_text: &str) -> Result<(), String> {
    check_commit_env(repo, false)?;
    for line in stdin_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() < 4 {
            continue;
        }
        let local_ref = cols[0];
        let local_oid = cols[1];
        let remote_ref = cols[2];
        let remote_oid = cols[3];
        if remote_ref.starts_with("refs/refinery/staging/")
            || remote_ref.starts_with("refs/heads/refinery/")
            || local_ref.starts_with("refs/refinery/staging/")
            || local_ref.starts_with("refs/heads/refinery/")
        {
            return Err(format!(
                "Pushing Refinery staging ref ({local_ref} -> {remote_ref}) is blocked. Run `cargo xtask flow promote` to sign and promote."
            ));
        }
        if remote_ref != "refs/heads/main" {
            continue;
        }
        if is_zero_oid(local_oid) {
            return Err("Deletion of refs/heads/main is blocked by pre-push guard.".to_owned());
        }
        if !is_zero_oid(remote_oid) {
            let ff_ok = Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["merge-base", "--is-ancestor", remote_oid, local_oid])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ff_ok {
                return Err(
                    "Non-fast-forward push to refs/heads/main is blocked. Rebase onto origin/main first."
                        .to_owned(),
                );
            }
        }
    }
    Ok(())
}

/// Validate `reference-transaction` hook stdin lines during the `prepared` phase.
pub fn check_ref_transaction(phase: &str, stdin_text: &str) -> Result<(), String> {
    if phase != "prepared" {
        return Ok(());
    }
    for line in stdin_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() < 3 {
            continue;
        }
        let new_val = cols[1];
        let ref_name = cols[2];
        if ref_name == "refs/heads/main" && is_zero_oid(new_val) {
            return Err(
                "Deletion of refs/heads/main is blocked by reference-transaction guard.".to_owned(),
            );
        }
    }
    Ok(())
}

fn any_rs_newer_than(dir: &Path, bin_mtime: SystemTime) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if any_rs_newer_than(&path, bin_mtime) {
                return true;
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(meta) = std::fs::metadata(&path)
            && let Ok(mtime) = meta.modified()
            && mtime > bin_mtime
        {
            return true;
        }
    }
    false
}

/// Returns `true` when `bin_path` exists and is at least as new as `Cargo.toml` and all `src/**/*.rs` files.
pub fn is_prebuilt_fresh(bin_path: &Path, crate_dir: &Path) -> bool {
    if !bin_path.is_file() {
        return false;
    }
    let Ok(bin_mtime) = std::fs::metadata(bin_path).and_then(|m| m.modified()) else {
        return false;
    };
    let manifest = crate_dir.join("Cargo.toml");
    if manifest.is_file()
        && let Ok(mtime) = std::fs::metadata(&manifest).and_then(|m| m.modified())
        && mtime > bin_mtime
    {
        return false;
    }
    let src_dir = crate_dir.join("src");
    !(src_dir.is_dir() && any_rs_newer_than(&src_dir, bin_mtime))
}

pub fn run_doctor(repo: &Path) -> String {
    let mut lines = Vec::new();
    let ts = now_epoch_secs();
    lines.push(format!("srx-flow doctor (epoch={ts})"));

    for tool in ["git", "cargo", "sccache", "gh"] {
        let status = Command::new(tool)
            .arg("--version")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .unwrap_or("ok")
                    .to_owned()
            });
        match status {
            Some(ver) => lines.push(format!("  [ok] {tool}: {ver}")),
            None if tool == "sccache" => {
                lines.push("  [info] sccache: not installed (optional Interop cache)".to_owned());
            }
            None if tool == "gh" => {
                lines.push(
                    "  [info] gh: not installed (optional for GitHub issue/report filing)"
                        .to_owned(),
                );
            }
            None => lines.push(format!("  [missing] {tool}: not found on PATH")),
        }
    }

    if let Ok(home) = env::var("HOME") {
        let bin_dir = PathBuf::from(home).join(".local").join("bin");
        for bin in [
            "srx-xtask",
            "srx-flow",
            "srx-docgen",
            "srx-track",
            "srx-research",
            "srx-dossier",
        ] {
            let path = bin_dir.join(bin);
            if path.is_file() {
                let crate_dir = repo.join("crates").join(bin);
                if crate_dir.is_dir() && !is_prebuilt_fresh(&path, &crate_dir) {
                    lines.push(format!(
                        "  [stale] installed: {} (rebuild with: cargo install --path crates/{bin} --locked --force --root ~/.local)",
                        path.display()
                    ));
                } else {
                    lines.push(format!("  [ok] installed: {}", path.display()));
                }
            } else {
                lines.push(format!(
                    "  [info] not installed: {} (run cargo install --path crates/{bin} --locked --root ~/.local)",
                    path.display()
                ));
            }
        }
    }

    for (label, args) in [
        ("user.email", &["config", "--get", "user.email"][..]),
        ("gpg.format", &["config", "--get", "gpg.format"][..]),
        ("commit.gpgsign", &["config", "--get", "commit.gpgsign"][..]),
        ("core.hooksPath", &["config", "--get", "core.hooksPath"][..]),
    ] {
        let val = git_output(repo, args).unwrap_or_else(|_| "<unset>".to_owned());
        lines.push(format!("  [git] {label}={}", val.trim()));
    }

    match crate::worktree::resolve_worktree_root(repo) {
        Ok(root) => lines.push(format!("  [ok] worktree_root={}", root.display())),
        Err(e) => lines.push(format!("  [error] worktree_root: {e}")),
    }

    if let Ok(common) = crate::worktree::common_git_dir(repo) {
        let holder =
            crate::lock::FlowLock::try_read_holder(&common).unwrap_or_else(|| "none".to_owned());
        lines.push(format!("  [lock] {holder}"));
    }

    match crate::doors::check_doors(repo) {
        Ok(issues) if issues.is_empty() => {
            let count = crate::doors::list_doors(repo).map(|d| d.len()).unwrap_or(0);
            lines.push(format!("  [ok] agents: {count} doors synced"));
        }
        Ok(issues) => {
            lines.push(format!("  [warn] agents: {} drift issue(s)", issues.len()));
        }
        Err(_) => {
            lines.push("  [info] agents: .agents/doors not found".to_owned());
        }
    }

    lines.join("\n")
}

fn find_worktree_meta_ancestor(path: &Path) -> Option<PathBuf> {
    let mut cur = path;
    loop {
        if cur.join(".srx-worktree.meta").is_file() {
            return Some(cur.to_path_buf());
        }
        cur = cur.parent()?;
    }
}

fn is_under_git_metadata(target: &Path, primary: &Path) -> bool {
    target.starts_with(primary.join(".git"))
}
