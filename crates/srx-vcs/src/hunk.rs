//! Clean-room inline Git gutter hunks, single-hunk/line staging patches, blame annotations,
//! commit draft validation, stash metadata, and hosting permalinks (`FF-161`).

use crate::VcsError;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Maximum lines per buffer processed by [`compute_gutter_hunks`].
pub const MAX_GUTTER_DIFF_LINES: usize = 8_192;
/// Maximum byte length for a normalized relative path in patches or permalinks.
pub const MAX_REL_PATH_BYTES: usize = 1_024;

/// Classification of one inline editor gutter diff hunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GutterHunkKind {
    Added,
    Modified,
    Deleted,
}

/// One contiguous inline diff hunk between `base` and `working`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GutterDiffHunk {
    /// 1-based start line in `base` (`0` when inserting before line 1).
    pub old_start: usize,
    pub old_count: usize,
    /// 1-based start line in `working` (`0` when deleting at start).
    pub new_start: usize,
    pub new_count: usize,
    pub kind: GutterHunkKind,
    pub old_lines: Vec<String>,
    pub new_lines: Vec<String>,
}

/// Metadata for a Git stash entry displayed in the Git panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitStashEntry {
    pub index: usize,
    pub branch: String,
    pub message: String,
    pub oid_hex: String,
}

/// One line-level Git blame annotation with optional AI-assistance marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineBlameAnnotation {
    pub line_1based: usize,
    pub oid_hex: String,
    pub author: String,
    pub summary: String,
    pub ai_assisted: bool,
}

/// Draft commit payload for the Git panel (defaults to SSH-signed commits).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitCommitDraft {
    pub subject: String,
    pub body: String,
    pub amend: bool,
    pub sign_ssh: bool,
}

impl Default for GitCommitDraft {
    fn default() -> Self {
        Self {
            subject: String::new(),
            body: String::new(),
            amend: false,
            sign_ssh: true,
        }
    }
}

impl GitCommitDraft {
    /// Validates subject/body bounds and rejects control or BiDi characters.
    pub fn validate(&self) -> Result<(), VcsError> {
        let subject = self.subject.trim();
        if subject.is_empty() || subject.len() > 256 {
            return Err(VcsError::Io(
                "commit subject must be 1..=256 bytes".to_owned(),
            ));
        }
        if has_bad_chars(subject, false) {
            return Err(VcsError::Io(
                "commit subject contains forbidden control or BiDi character".to_owned(),
            ));
        }
        if self.body.len() > 64 * 1024 || has_bad_chars(&self.body, true) {
            return Err(VcsError::Io(
                "commit body invalid or exceeds 64 KiB".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Supported Git hosting providers for canonical HTTPS permalinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostingProvider {
    GitHub,
    GitLab,
    Codeberg,
    Bitbucket,
    SourceHut,
}

impl HostingProvider {
    /// Detects provider conventions from a normalized lowercase host name.
    pub fn from_host(host: &str) -> Self {
        let lower = host.to_ascii_lowercase();
        if lower == "gitlab.com" || lower.contains("gitlab") {
            Self::GitLab
        } else if lower == "codeberg.org" || lower.contains("gitea") || lower.contains("forgejo") {
            Self::Codeberg
        } else if lower == "bitbucket.org" || lower.contains("bitbucket") {
            Self::Bitbucket
        } else if lower == "git.sr.ht" || lower.ends_with(".sr.ht") {
            Self::SourceHut
        } else {
            Self::GitHub
        }
    }
}

fn is_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn has_bad_chars(s: &str, allow_newlines: bool) -> bool {
    s.chars().any(|c| {
        is_bidi(c) || (c.is_control() && (!allow_newlines || !matches!(c, '\n' | '\r' | '\t')))
    })
}

fn validate_rel_path(rel_path: &str) -> Result<String, VcsError> {
    if rel_path.trim().is_empty() || rel_path.len() > MAX_REL_PATH_BYTES {
        return Err(VcsError::Io(
            "relative path must be 1..=1024 bytes".to_owned(),
        ));
    }
    if rel_path.starts_with('/')
        || rel_path.starts_with('\\')
        || rel_path.contains('\\')
        || has_bad_chars(rel_path, false)
    {
        return Err(VcsError::Io(
            "relative path must be clean POSIX relative path".to_owned(),
        ));
    }
    for seg in rel_path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(VcsError::Io(format!(
                "invalid path segment in `{rel_path}`"
            )));
        }
    }
    Ok(rel_path.to_owned())
}

fn split_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.len() > MAX_GUTTER_DIFF_LINES {
        lines.truncate(MAX_GUTTER_DIFF_LINES);
    }
    lines
}

/// Computes deterministic contiguous [`GutterDiffHunk`]s between `base` and `working`.
pub fn compute_gutter_hunks(base: &str, working: &str) -> Vec<GutterDiffHunk> {
    let a = split_lines(base);
    let b = split_lines(working);
    if a == b {
        return Vec::new();
    }

    // Trim shared prefix and suffix for O(n) fast path on typical edits.
    let mut prefix = 0usize;
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < (a.len() - prefix)
        && suffix < (b.len() - prefix)
        && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let a_mid = &a[prefix..a.len() - suffix];
    let b_mid = &b[prefix..b.len() - suffix];
    let n = a_mid.len();
    let m = b_mid.len();

    // Use bounded LCS table for accurate multi-hunk grouping on reasonable mid slices.
    if n.saturating_mul(m) > 250_000 {
        let kind = if n == 0 {
            GutterHunkKind::Added
        } else if m == 0 {
            GutterHunkKind::Deleted
        } else {
            GutterHunkKind::Modified
        };
        return vec![GutterDiffHunk {
            old_start: if n == 0 { prefix } else { prefix + 1 },
            old_count: n,
            new_start: if m == 0 { prefix } else { prefix + 1 },
            new_count: m,
            kind,
            old_lines: a_mid.iter().map(|s| (*s).to_owned()).collect(),
            new_lines: b_mid.iter().map(|s| (*s).to_owned()).collect(),
        }];
    }

    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a_mid[i] == b_mid[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut hunks = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < n || j < m {
        if i < n && j < m && a_mid[i] == b_mid[j] {
            i += 1;
            j += 1;
            continue;
        }
        let h_i = i;
        let h_j = j;
        while (i < n || j < m) && !(i < n && j < m && a_mid[i] == b_mid[j]) {
            if i < n && (j == m || dp[i + 1][j] >= dp[i][j + 1]) {
                i += 1;
            } else if j < m {
                j += 1;
            }
        }
        let old_count = i - h_i;
        let new_count = j - h_j;
        let kind = if old_count == 0 {
            GutterHunkKind::Added
        } else if new_count == 0 {
            GutterHunkKind::Deleted
        } else {
            GutterHunkKind::Modified
        };
        hunks.push(GutterDiffHunk {
            old_start: if old_count == 0 {
                prefix + h_i
            } else {
                prefix + h_i + 1
            },
            old_count,
            new_start: if new_count == 0 {
                prefix + h_j
            } else {
                prefix + h_j + 1
            },
            new_count,
            kind,
            old_lines: a_mid[h_i..i].iter().map(|s| (*s).to_owned()).collect(),
            new_lines: b_mid[h_j..j].iter().map(|s| (*s).to_owned()).collect(),
        });
    }
    hunks
}

/// Builds a unified patch suitable for `git apply --cached` staging a single hunk.
pub fn build_hunk_stage_patch(rel_path: &str, hunk: &GutterDiffHunk) -> Result<String, VcsError> {
    let clean = validate_rel_path(rel_path)?;
    let mut patch = String::new();
    let _ = writeln!(patch, "diff --git a/{clean} b/{clean}");
    let _ = writeln!(patch, "--- a/{clean}");
    let _ = writeln!(patch, "+++ b/{clean}");
    let _ = writeln!(
        patch,
        "@@ -{},{} +{},{} @@",
        hunk.old_start, hunk.old_count, hunk.new_start, hunk.new_count
    );
    for line in &hunk.old_lines {
        let _ = writeln!(patch, "-{line}");
    }
    for line in &hunk.new_lines {
        let _ = writeln!(patch, "+{line}");
    }
    Ok(patch)
}

/// Builds a unified patch staging only the selected 1-based working-tree lines inside `hunk`.
pub fn build_line_stage_patch(
    rel_path: &str,
    hunk: &GutterDiffHunk,
    selected_new_lines: &[usize],
) -> Result<String, VcsError> {
    let clean = validate_rel_path(rel_path)?;
    let mut kept_new = Vec::new();
    for (offset, line) in hunk.new_lines.iter().enumerate() {
        let line_no = hunk.new_start.saturating_add(offset);
        if selected_new_lines.contains(&line_no) {
            kept_new.push(line.clone());
        }
    }
    if kept_new.is_empty() && hunk.old_lines.is_empty() {
        return Err(VcsError::Io(
            "no changed lines selected inside hunk".to_owned(),
        ));
    }
    let new_count = kept_new.len();
    let new_start = if new_count == 0 {
        hunk.new_start.saturating_sub(1)
    } else {
        hunk.new_start
    };
    let mut patch = String::new();
    let _ = writeln!(patch, "diff --git a/{clean} b/{clean}");
    let _ = writeln!(patch, "--- a/{clean}");
    let _ = writeln!(patch, "+++ b/{clean}");
    let _ = writeln!(
        patch,
        "@@ -{},{} +{},{} @@",
        hunk.old_start, hunk.old_count, new_start, new_count
    );
    for line in &hunk.old_lines {
        let _ = writeln!(patch, "-{line}");
    }
    for line in &kept_new {
        let _ = writeln!(patch, "+{line}");
    }
    Ok(patch)
}

/// Reverts a single [`GutterDiffHunk`] inside `working` back to its `old_lines`.
pub fn revert_hunk_in_text(working: &str, hunk: &GutterDiffHunk) -> Result<String, VcsError> {
    let trailing_nl = working.ends_with('\n');
    let mut lines: Vec<String> = working.lines().map(str::to_owned).collect();
    let start_idx = if hunk.new_count == 0 {
        hunk.new_start.min(lines.len())
    } else {
        hunk.new_start.saturating_sub(1)
    };
    let end_idx = start_idx.saturating_add(hunk.new_count);
    if end_idx > lines.len() {
        return Err(VcsError::Io(
            "hunk range exceeds working buffer line count".to_owned(),
        ));
    }
    lines.splice(start_idx..end_idx, hunk.old_lines.clone());
    let mut out = lines.join("\n");
    if trailing_nl && !out.is_empty() {
        out.push('\n');
    }
    Ok(out)
}

fn validate_rev(rev: &str) -> Result<&str, VcsError> {
    if rev.trim().is_empty()
        || rev.len() > 128
        || rev.starts_with('-')
        || has_bad_chars(rev, false)
        || !rev
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
    {
        return Err(VcsError::Io(format!("invalid revision `{rev}`")));
    }
    Ok(rev)
}

fn parse_remote_host_and_repo(remote_url: &str) -> Result<(String, String), VcsError> {
    let trimmed = remote_url.trim();
    if trimmed.is_empty() || has_bad_chars(trimmed, false) {
        return Err(VcsError::Io("invalid remote URL".to_owned()));
    }
    let (host, raw_repo) = if let Some(rest) = trimmed.strip_prefix("https://") {
        let (authority, path) = rest
            .split_once('/')
            .ok_or_else(|| VcsError::Io("remote HTTPS URL missing repo path".to_owned()))?;
        if authority.contains('@') {
            return Err(VcsError::Io(
                "credentials/userinfo rejected in HTTPS remote URL".to_owned(),
            ));
        }
        (authority.to_owned(), path.to_owned())
    } else if let Some(rest) = trimmed.strip_prefix("ssh://") {
        let (authority, path) = rest
            .split_once('/')
            .ok_or_else(|| VcsError::Io("remote SSH URL missing repo path".to_owned()))?;
        let host_port = authority
            .rsplit_once('@')
            .map(|(_, h)| h)
            .unwrap_or(authority);
        let host = host_port
            .split_once(':')
            .map(|(h, _)| h)
            .unwrap_or(host_port);
        (host.to_owned(), path.to_owned())
    } else if let Some(rest) = trimmed.strip_prefix("git@") {
        let (host, path) = rest
            .split_once(':')
            .ok_or_else(|| VcsError::Io("SCP-style remote URL missing ':'".to_owned()))?;
        (host.to_owned(), path.to_owned())
    } else {
        return Err(VcsError::Io(
            "unsupported remote URL scheme (use https://, ssh://, or git@)".to_owned(),
        ));
    };

    let clean_host = host.trim().to_ascii_lowercase();
    if clean_host.is_empty()
        || clean_host.starts_with('-')
        || clean_host.contains(['/', ' ', '?', '#'])
    {
        return Err(VcsError::Io("invalid remote host".to_owned()));
    }
    let repo = raw_repo
        .trim_matches('/')
        .strip_suffix(".git")
        .unwrap_or_else(|| raw_repo.trim_matches('/'));
    if repo.is_empty() || repo.contains("..") || repo.contains(['?', '#']) {
        return Err(VcsError::Io("invalid repository path".to_owned()));
    }
    Ok((clean_host, repo.to_owned()))
}

/// Normalizes a Git remote URL and builds a canonical HTTPS permalink with line anchor.
pub fn build_hosting_permalink(
    remote_url: &str,
    rev: &str,
    rel_path: &str,
    line_range: Option<(usize, usize)>,
) -> Result<String, VcsError> {
    let (host, repo) = parse_remote_host_and_repo(remote_url)?;
    let rev = validate_rev(rev)?;
    let path = validate_rel_path(rel_path)?;
    let provider = HostingProvider::from_host(&host);

    let base = match provider {
        HostingProvider::GitHub => format!("https://{host}/{repo}/blob/{rev}/{path}"),
        HostingProvider::GitLab => format!("https://{host}/{repo}/-/blob/{rev}/{path}"),
        HostingProvider::Codeberg => format!("https://{host}/{repo}/src/commit/{rev}/{path}"),
        HostingProvider::Bitbucket => format!("https://{host}/{repo}/src/{rev}/{path}"),
        HostingProvider::SourceHut => format!("https://{host}/{repo}/tree/{rev}/item/{path}"),
    };

    let anchor = match line_range {
        None => String::new(),
        Some((start, end)) => {
            let s = start.max(1);
            let e = end.max(s);
            match provider {
                HostingProvider::GitHub | HostingProvider::GitLab | HostingProvider::Codeberg => {
                    if s == e {
                        format!("#L{s}")
                    } else {
                        format!("#L{s}-L{e}")
                    }
                }
                HostingProvider::Bitbucket => {
                    if s == e {
                        format!("#lines-{s}")
                    } else {
                        format!("#lines-{s}:{e}")
                    }
                }
                HostingProvider::SourceHut => format!("#L{s}"),
            }
        }
    };

    Ok(format!("{base}{anchor}"))
}
