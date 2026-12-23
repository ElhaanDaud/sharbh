use crate::json::{JsonValue, parse_json};
use crate::report::scan_secret_residue;
use crate::worktree::{git_output, hardened_git_cmd, is_valid_git_hex_oid, validate_git_ref};
use std::path::Path;
use std::process::Command;

const WORKFLOW_LABELS: &[&str] = &["claimed", "verifying", "clarify", "blocked"];
/// Maximum byte length allowed for issue comment bodies and close summaries (`64 KiB`).
pub const MAX_ISSUE_COMMENT_BYTES: usize = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentMode {
    Plain,
    Clarify,
    Blocked,
    Decision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiState {
    Green,
    Pending,
    Failed,
    NotFound,
}

impl CiState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Pending => "pending",
            Self::Failed => "failed",
            Self::NotFound => "not-found",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiStatusReport {
    pub commit: String,
    pub on_origin_main: bool,
    pub state: CiState,
    pub runs_checked: usize,
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

pub fn validate_repo_slug(slug: &str) -> Result<(), String> {
    if slug.is_empty() || slug.len() > 128 {
        return Err(format!("invalid GitHub repository slug '{slug}'"));
    }
    let Some((owner, name)) = slug.split_once('/') else {
        return Err(format!("invalid GitHub repository slug '{slug}'"));
    };
    if owner.is_empty()
        || name.is_empty()
        || name.contains('/')
        || owner.starts_with('-')
        || name.starts_with('-')
        || slug.contains("..")
        || slug.contains(['\\', '?', '#'])
        || slug
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_bidi_override(c))
    {
        return Err(format!("invalid GitHub repository slug '{slug}'"));
    }
    Ok(())
}

pub fn validate_gh_label(label: &str) -> Result<(), String> {
    if label.is_empty()
        || label.len() > 64
        || label.starts_with('-')
        || label
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_bidi_override(c))
    {
        return Err(format!("invalid GitHub label '{label}'"));
    }
    Ok(())
}

pub fn validate_gh_assignee(assignee: &str) -> Result<(), String> {
    if assignee == "@me" {
        return Ok(());
    }
    if assignee.is_empty()
        || assignee.len() > 64
        || assignee.starts_with('-')
        || assignee
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_bidi_override(c))
    {
        return Err(format!("invalid GitHub assignee '{assignee}'"));
    }
    Ok(())
}

/// Parse a GitHub SSH or HTTPS remote URL into `owner/name`.
pub fn parse_github_remote(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    let rest = if let Some(r) = trimmed.strip_prefix("git@github.com:") {
        r
    } else if let Some(r) = trimmed.strip_prefix("ssh://git@github.com/") {
        r
    } else if let Some(r) = trimmed.strip_prefix("https://github.com/") {
        r
    } else {
        return Err(format!(
            "unsupported origin remote URL '{trimmed}'. Pass --target-repo <owner/name>."
        ));
    };
    let clean = rest.strip_suffix(".git").unwrap_or(rest).trim_matches('/');
    validate_repo_slug(clean).map_err(|_| {
        format!("invalid GitHub repository path '{clean}'. Pass --target-repo <owner/name>.")
    })?;
    Ok(clean.to_owned())
}

pub fn resolve_target_repo(repo: &Path, explicit: Option<&str>) -> Result<String, String> {
    if let Some(val) = explicit {
        let trimmed = val.trim();
        validate_repo_slug(trimmed)
            .map_err(|_| format!("invalid --target-repo '{trimmed}'. Expected '<owner/name>'."))?;
        return Ok(trimmed.to_owned());
    }
    let url = git_output(repo, &["remote", "get-url", "origin"])?;
    parse_github_remote(&url)
}

fn run_gh(args: &[String]) -> Result<String, String> {
    let out = Command::new("gh").args(args).output().map_err(|e| {
        format!("failed to run 'gh' CLI: {e}. Install GitHub CLI (gh) and run `gh auth login`.")
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(format!("gh {:?} failed: {err}", args));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn extract_labels(item: &JsonValue) -> Vec<String> {
    let Some(arr) = item.get_array("labels") else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|l| l.get_str("name").or_else(|| l.as_str()).map(str::to_owned))
        .collect()
}

fn extract_assignees(item: &JsonValue) -> Vec<String> {
    let Some(arr) = item.get_array("assignees") else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|a| a.get_str("login").or_else(|| a.as_str()).map(str::to_owned))
        .collect()
}

/// Format a comment body and fail closed on secret residue before any network call.
pub fn prepare_comment_body(body: &str, mode: CommentMode) -> Result<String, String> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err("comment body cannot be empty.".to_owned());
    }
    if trimmed.len() > MAX_ISSUE_COMMENT_BYTES {
        return Err(format!(
            "comment body exceeds {MAX_ISSUE_COMMENT_BYTES} byte limit."
        ));
    }
    if trimmed.chars().any(|c| c == '\0' || is_bidi_override(c)) {
        return Err("comment body contains forbidden NUL or BiDi characters.".to_owned());
    }
    let formatted = match mode {
        CommentMode::Decision => {
            if trimmed.starts_with("Decision:") {
                trimmed.to_owned()
            } else {
                format!("Decision: {trimmed}")
            }
        }
        CommentMode::Plain | CommentMode::Clarify | CommentMode::Blocked => trimmed.to_owned(),
    };
    let hits = scan_secret_residue(&formatted);
    if !hits.is_empty() {
        return Err(format!("SECRET_RESIDUE: {}", hits.join("; ")));
    }
    Ok(formatted)
}

/// Fetch open issues (or specific issue numbers) via `gh` and filter workflow labels.
pub fn fetch_issues(
    repo: &Path,
    target_repo: Option<&str>,
    issue_nums: &[u64],
    labels: &[String],
    as_json: bool,
) -> Result<String, String> {
    let target = resolve_target_repo(repo, target_repo)?;
    let mut items = Vec::new();

    if !issue_nums.is_empty() {
        for num in issue_nums {
            let args = vec![
                "issue".to_owned(),
                "view".to_owned(),
                num.to_string(),
                "--repo".to_owned(),
                target.clone(),
                "--json".to_owned(),
                "number,title,state,labels,assignees,updatedAt,url".to_owned(),
            ];
            let raw = run_gh(&args)?;
            let parsed = parse_json(&raw)?;
            items.push(parsed);
        }
    } else {
        let mut args = vec![
            "issue".to_owned(),
            "list".to_owned(),
            "--repo".to_owned(),
            target.clone(),
            "--state".to_owned(),
            "open".to_owned(),
            "--limit".to_owned(),
            "50".to_owned(),
            "--json".to_owned(),
            "number,title,state,labels,assignees,updatedAt,url".to_owned(),
        ];
        for label in labels {
            validate_gh_label(label)?;
            args.push("--label".to_owned());
            args.push(label.clone());
        }
        let raw = run_gh(&args)?;
        if let JsonValue::Array(arr) = parse_json(&raw)? {
            let explicit_clarify = labels.iter().any(|l| l == "clarify");
            let explicit_claimed = labels.iter().any(|l| l == "claimed");
            for item in arr {
                let item_labels = extract_labels(&item);
                if !explicit_clarify && item_labels.iter().any(|l| l == "clarify") {
                    continue;
                }
                if !explicit_claimed && item_labels.iter().any(|l| l == "claimed") {
                    continue;
                }
                items.push(item);
            }
        }
    }

    if as_json {
        return Ok(JsonValue::Array(items).to_pretty_string());
    }
    if items.is_empty() {
        return Ok(format!("No matching open issues in {target}."));
    }
    let mut lines = Vec::new();
    for item in &items {
        let num = item.get_u64("number").unwrap_or(0);
        let title = item.get_str("title").unwrap_or("-");
        let state = item.get_str("state").unwrap_or("-");
        let item_labels = extract_labels(item).join(",");
        let assignees = extract_assignees(item).join(",");
        let updated = item.get_str("updatedAt").unwrap_or("-");
        let url = item.get_str("url").unwrap_or("-");
        lines.push(format!(
            "#{num} | {state} | labels=[{item_labels}] | assignees=[{assignees}] | updated={updated} | {title} | {url}"
        ));
    }
    Ok(lines.join("\n"))
}

/// Claim an issue for active work, refusing foreign claims unless `--reclaim` is passed.
pub fn claim_issue(
    repo: &Path,
    target_repo: Option<&str>,
    issue_num: u64,
    assignee: Option<&str>,
    reclaim: bool,
) -> Result<String, String> {
    if issue_num == 0 {
        return Err("issue number must be greater than zero.".to_owned());
    }
    let target = resolve_target_repo(repo, target_repo)?;
    let view_raw = run_gh(&[
        "issue".to_owned(),
        "view".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
        "--json".to_owned(),
        "labels,assignees".to_owned(),
    ])?;
    let view = parse_json(&view_raw)?;
    let current_labels = extract_labels(&view);
    let current_assignees = extract_assignees(&view);

    let chosen_assignee = assignee.unwrap_or("@me");
    validate_gh_assignee(chosen_assignee)?;
    let foreign_claim = current_labels.iter().any(|l| l == "claimed")
        && !current_assignees.is_empty()
        && !current_assignees.iter().any(|a| a == chosen_assignee);
    if foreign_claim && !reclaim {
        return Err(format!(
            "issue #{issue_num} is already claimed by [{}]. Pass --reclaim only for stale (>4h) claims.",
            current_assignees.join(", ")
        ));
    }

    let mut args = vec![
        "issue".to_owned(),
        "edit".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
        "--add-label".to_owned(),
        "claimed".to_owned(),
        "--add-assignee".to_owned(),
        chosen_assignee.to_owned(),
    ];
    for lbl in ["clarify", "blocked", "verifying"] {
        if current_labels.iter().any(|l| l == lbl) {
            args.push("--remove-label".to_owned());
            args.push(lbl.to_owned());
        }
    }
    if reclaim {
        for old in &current_assignees {
            if old != chosen_assignee && validate_gh_assignee(old).is_ok() {
                args.push("--remove-assignee".to_owned());
                args.push(old.clone());
            }
        }
    }
    let _ = run_gh(&args)?;
    Ok(format!(
        "OK: claimed #{issue_num} in {target} (assignee={chosen_assignee})"
    ))
}

/// Post a secret-screened comment and optionally apply `clarify` or `blocked` labels.
pub fn comment_issue(
    repo: &Path,
    target_repo: Option<&str>,
    issue_num: u64,
    body: &str,
    mode: CommentMode,
) -> Result<String, String> {
    if issue_num == 0 {
        return Err("issue number must be greater than zero.".to_owned());
    }
    let formatted = prepare_comment_body(body, mode)?;
    let target = resolve_target_repo(repo, target_repo)?;

    let _ = run_gh(&[
        "issue".to_owned(),
        "comment".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
        "--body".to_owned(),
        formatted,
    ])?;

    match mode {
        CommentMode::Clarify => {
            let _ = run_gh(&[
                "issue".to_owned(),
                "edit".to_owned(),
                issue_num.to_string(),
                "--repo".to_owned(),
                target.clone(),
                "--add-label".to_owned(),
                "clarify".to_owned(),
                "--remove-label".to_owned(),
                "claimed".to_owned(),
            ]);
        }
        CommentMode::Blocked => {
            let _ = run_gh(&[
                "issue".to_owned(),
                "edit".to_owned(),
                issue_num.to_string(),
                "--repo".to_owned(),
                target.clone(),
                "--add-label".to_owned(),
                "blocked".to_owned(),
                "--remove-label".to_owned(),
                "claimed".to_owned(),
            ]);
        }
        CommentMode::Plain | CommentMode::Decision => {}
    }

    Ok(format!("OK: posted comment on #{issue_num} in {target}"))
}

/// Evaluate `origin/main` ancestry and GitHub Actions workflow status for a commit.
pub fn ci_status(
    repo: &Path,
    target_repo: Option<&str>,
    commit_ref: &str,
) -> Result<CiStatusReport, String> {
    validate_git_ref(commit_ref)?;
    let target = resolve_target_repo(repo, target_repo)?;
    let sha = git_output(repo, &["rev-parse", commit_ref])?
        .trim()
        .to_owned();
    if !is_valid_git_hex_oid(&sha) {
        return Err(format!("invalid resolved commit SHA '{sha}'"));
    }
    let on_origin_main = hardened_git_cmd(repo)
        .args(["merge-base", "--is-ancestor", &sha, "origin/main"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let raw = run_gh(&[
        "run".to_owned(),
        "list".to_owned(),
        "--repo".to_owned(),
        target,
        "--commit".to_owned(),
        sha.clone(),
        "--json".to_owned(),
        "status,conclusion,workflowName,url".to_owned(),
        "--limit".to_owned(),
        "20".to_owned(),
    ])?;
    let parsed = parse_json(&raw)?;
    let mut runs_checked = 0usize;
    let mut any_failed = false;
    let mut any_pending = false;
    let mut any_success = false;

    if let JsonValue::Array(runs) = parsed {
        runs_checked = runs.len();
        for r in runs {
            let status = r.get_str("status").unwrap_or("");
            let conclusion = r.get_str("conclusion").unwrap_or("");
            if status != "completed" {
                any_pending = true;
            } else if conclusion == "success" || conclusion == "skipped" || conclusion == "neutral"
            {
                any_success = true;
            } else {
                any_failed = true;
            }
        }
    }

    let state = if any_failed {
        CiState::Failed
    } else if any_pending {
        CiState::Pending
    } else if any_success {
        CiState::Green
    } else {
        CiState::NotFound
    };

    Ok(CiStatusReport {
        commit: sha,
        on_origin_main,
        state,
        runs_checked,
    })
}

/// Close an issue with class validation, secret screening, and CI verification for code fixes.
pub fn close_issue(
    repo: &Path,
    target_repo: Option<&str>,
    issue_num: u64,
    class: &str,
    summary: &str,
    commit: Option<&str>,
) -> Result<String, String> {
    if issue_num == 0 {
        return Err("issue number must be greater than zero.".to_owned());
    }
    let reason = match class {
        "fix" | "already-fixed" | "enhancement" => "completed",
        "working-as-designed" | "duplicate" | "wontfix" => "not planned",
        other => {
            return Err(format!(
                "invalid --class '{other}'. Allowed: fix, already-fixed, enhancement, working-as-designed, duplicate, wontfix."
            ));
        }
    };
    let clean_summary = summary.trim();
    if clean_summary.is_empty() {
        return Err("--summary cannot be empty.".to_owned());
    }
    if clean_summary.len() > MAX_ISSUE_COMMENT_BYTES {
        return Err(format!(
            "--summary exceeds {MAX_ISSUE_COMMENT_BYTES} byte limit."
        ));
    }
    if clean_summary
        .chars()
        .any(|c| c == '\0' || is_bidi_override(c))
    {
        return Err("--summary contains forbidden NUL or BiDi characters.".to_owned());
    }
    let hits = scan_secret_residue(clean_summary);
    if !hits.is_empty() {
        return Err(format!("SECRET_RESIDUE: {}", hits.join("; ")));
    }

    let target = resolve_target_repo(repo, target_repo)?;
    let requires_ci = matches!(class, "fix" | "already-fixed" | "enhancement");
    let mut commit_note = String::new();

    if requires_ci {
        let commit_ref = commit.ok_or_else(|| {
            format!("--commit <ref> is required when closing with --class '{class}'.")
        })?;
        let status = ci_status(repo, Some(&target), commit_ref)?;
        if !status.on_origin_main {
            return Err(format!(
                "commit {} is not an ancestor of origin/main. Push and rebase before closing #{issue_num}.",
                &status.commit[..status.commit.len().min(10)]
            ));
        }
        if status.state != CiState::Green {
            let _ = run_gh(&[
                "issue".to_owned(),
                "edit".to_owned(),
                issue_num.to_string(),
                "--repo".to_owned(),
                target.clone(),
                "--add-label".to_owned(),
                "verifying".to_owned(),
                "--remove-label".to_owned(),
                "claimed".to_owned(),
            ]);
            return Err(format!(
                "CI status for {} is '{}' (runs={}). Labeled #{issue_num} as 'verifying'; rerun close after CI is green.",
                &status.commit[..status.commit.len().min(10)],
                status.state.as_str(),
                status.runs_checked
            ));
        }
        commit_note = format!(
            " (commit `{}`)",
            &status.commit[..status.commit.len().min(10)]
        );
    }

    let comment = format!("Closed as `{class}`{commit_note}: {clean_summary}");
    let _ = run_gh(&[
        "issue".to_owned(),
        "comment".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
        "--body".to_owned(),
        comment,
    ])?;

    let mut edit_args = vec![
        "issue".to_owned(),
        "edit".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
    ];
    for lbl in WORKFLOW_LABELS {
        edit_args.push("--remove-label".to_owned());
        edit_args.push((*lbl).to_owned());
    }
    let _ = run_gh(&edit_args);

    let _ = run_gh(&[
        "issue".to_owned(),
        "close".to_owned(),
        issue_num.to_string(),
        "--repo".to_owned(),
        target.clone(),
        "--reason".to_owned(),
        reason.to_owned(),
    ])?;

    Ok(format!(
        "OK: closed #{issue_num} in {target} as {class} ({reason})"
    ))
}
