use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredReport {
    pub total_rows: usize,
    pub open_rows: usize,
    pub closed_rows: usize,
    pub open_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredIssue {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredGateResult {
    pub current: DeferredReport,
    pub baseline_open: usize,
    pub adr_recorded: bool,
    pub passed: bool,
}

pub fn parse_deferred_md(text: &str) -> (DeferredReport, Vec<DeferredIssue>) {
    let mut total_rows = 0usize;
    let mut open_rows = 0usize;
    let mut closed_rows = 0usize;
    let mut open_ids = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut issues = Vec::new();

    let mut in_fence = false;
    let mut fence_char = '\0';
    let mut fence_len = 0usize;

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if update_fence(line, &mut in_fence, &mut fence_char, &mut fence_len) || in_fence {
            continue;
        }
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells = split_table_row(trimmed);
        let Some(first) = cells.first() else {
            continue;
        };
        let id = first.trim().trim_matches('`').trim();
        if !id.starts_with("DEF-") {
            continue;
        }
        if cells.len() < 4 {
            issues.push(DeferredIssue {
                line: line_no,
                message: format!(
                    "Row `{id}` has {} column(s); expected 4 (ID, Spec Ref, Enforced By, Rationale).",
                    cells.len()
                ),
            });
            continue;
        }
        if !seen_ids.insert(id.to_owned()) {
            issues.push(DeferredIssue {
                line: line_no,
                message: format!("Duplicate deferred entry ID `{id}`."),
            });
            continue;
        }

        total_rows += 1;
        let enforced_by = cells[2].trim();
        if enforced_by.is_empty() {
            open_rows += 1;
            open_ids.push(id.to_owned());
        } else {
            closed_rows += 1;
        }
    }

    (
        DeferredReport {
            total_rows,
            open_rows,
            closed_rows,
            open_ids,
        },
        issues,
    )
}

pub fn check_deferred_gate(
    root: &Path,
    base_ref: Option<&str>,
    explicit_baseline: Option<usize>,
) -> Result<DeferredGateResult, String> {
    let deferred_path = root.join("DEFERRED.md");
    if !deferred_path.is_file() {
        return Ok(DeferredGateResult {
            current: DeferredReport {
                total_rows: 0,
                open_rows: 0,
                closed_rows: 0,
                open_ids: Vec::new(),
            },
            baseline_open: 0,
            adr_recorded: false,
            passed: true,
        });
    }

    let text = fs::read_to_string(&deferred_path)
        .map_err(|e| format!("failed to read DEFERRED.md: {e}"))?;
    let (current, issues) = parse_deferred_md(&text);
    if !issues.is_empty() {
        let details: Vec<String> = issues
            .iter()
            .map(|i| format!("DEFERRED.md:{} {}", i.line, i.message))
            .collect();
        return Err(details.join("\n"));
    }

    let effective_ref = base_ref.unwrap_or("HEAD~1");
    let baseline_open = if let Some(b) = explicit_baseline {
        b
    } else if let Some(prev_text) = git_show_file(root, effective_ref, "DEFERRED.md") {
        let (prev_report, prev_issues) = parse_deferred_md(&prev_text);
        if prev_issues.is_empty() {
            prev_report.open_rows
        } else {
            current.open_rows
        }
    } else {
        current.open_rows
    };

    if current.open_rows <= baseline_open {
        return Ok(DeferredGateResult {
            current,
            baseline_open,
            adr_recorded: false,
            passed: true,
        });
    }

    let adr_recorded = has_adr_change(root, effective_ref);
    Ok(DeferredGateResult {
        current,
        baseline_open,
        adr_recorded,
        passed: adr_recorded,
    })
}

fn split_table_row(line: &str) -> Vec<&str> {
    let inner = line.strip_prefix('|').unwrap_or(line);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').collect()
}

fn update_fence(
    line: &str,
    in_fence: &mut bool,
    fence_char: &mut char,
    fence_len: &mut usize,
) -> bool {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first != '`' && first != '~' {
        return false;
    }
    let count = trimmed.chars().take_while(|&c| c == first).count();
    if count < 3 {
        return false;
    }
    if !*in_fence {
        *in_fence = true;
        *fence_char = first;
        *fence_len = count;
        true
    } else if first == *fence_char && count >= *fence_len {
        let rest = &trimmed[count..];
        if rest.trim().is_empty() {
            *in_fence = false;
            *fence_char = '\0';
            *fence_len = 0;
            true
        } else {
            false
        }
    } else {
        false
    }
}

fn git_show_file(root: &Path, git_ref: &str, rel_path: &str) -> Option<String> {
    let spec = format!("{git_ref}:{rel_path}");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["show", &spec])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

fn has_adr_change(root: &Path, base_ref: &str) -> bool {
    let mut changed = Vec::new();
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "--name-only", base_ref, "--", "adr/"])
        .output()
        && out.status.success()
        && let Ok(stdout) = String::from_utf8(out.stdout)
    {
        changed.extend(stdout.lines().map(str::to_owned));
    }
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--others", "--exclude-standard", "--", "adr/"])
        .output()
        && out.status.success()
        && let Ok(stdout) = String::from_utf8(out.stdout)
    {
        changed.extend(stdout.lines().map(str::to_owned));
    }
    changed
        .iter()
        .any(|p| p.starts_with("adr/") && p.ends_with(".md") && p != "adr/README.md")
}
