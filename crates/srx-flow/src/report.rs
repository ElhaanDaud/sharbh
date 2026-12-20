use crate::issue::resolve_target_repo;
use crate::json::{JsonValue, parse_json};
use crate::lock::now_epoch_secs;
use crate::worktree::git_output;
use std::env;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

pub const BUG_SCHEMA: &str = "sharbh.report/v1";
pub const FEATURE_SCHEMA: &str = "sharbh.feature/v1";
pub const MAX_INPUT_BYTES: usize = 1_048_576;
pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_BODY_CHARS: usize = 65_536;

const ALLOWED_SURFACES: &[&str] = &["cli", "tui", "gui", "web", "mobile", "tablet", "tv", "docs"];
const ALLOWED_SYMPTOMS: &[&str] = &[
    "crash",
    "wrong-result",
    "regression",
    "doc-or-spec-defect",
    "security-policy",
];
const ALLOWED_RELEASES: &[&str] = &["v0.1.0", "v0.2.0", "v0.3.0", "v0.4.0"];

const ALLOWED_EMAIL_EXACT: &[&str] = &["sarvex.jatasra@gmail.com"];
const ALLOWED_EMAIL_DOMAINS: &[&str] = &["example.com", "example.org", "example.net"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedReport {
    pub kind: String,
    pub title: String,
    pub surface: String,
    pub labels: Vec<String>,
    pub rendered_body: String,
    pub body_sha256: String,
    pub redactions: usize,
    pub warnings: Vec<String>,
}

/// Compute lowercase SHA-256 hex digest using host OS tools (`shasum` or `sha256sum`).
pub fn sha256_hex(data: &[u8]) -> Result<String, String> {
    for (prog, args) in [("shasum", &["-a", "256"][..]), ("sha256sum", &[][..])] {
        let mut child = match Command::new(prog)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => continue,
        };
        if let Some(mut stdin) = child.stdin.take()
            && stdin.write_all(data).is_err()
        {
            continue;
        }
        let Ok(out) = child.wait_with_output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let hex = text.split_whitespace().next().unwrap_or("");
        if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(hex.to_ascii_lowercase());
        }
    }
    Err("SHA-256 tool not found. Install shasum or sha256sum.".to_owned())
}

/// Scan text for secret tokens, private keys, credential assignments, and private email addresses.
pub fn scan_secret_residue(text: &str) -> Vec<String> {
    let mut hits = Vec::new();

    if text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----") {
        hits.push("PEM private key block detected".to_owned());
    }

    // AWS access key IDs (AKIA + 16 uppercase alnum).
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 20 <= bytes.len() {
        if &bytes[i..i + 4] == b"AKIA"
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
            && bytes[i + 4..i + 20]
                .iter()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            hits.push("AWS access key ID detected".to_owned());
            break;
        }
        i += 1;
    }

    for (prefix, label) in [
        ("ghp_", "GitHub personal access token"),
        ("gho_", "GitHub OAuth token"),
        ("ghu_", "GitHub user-to-server token"),
        ("ghs_", "GitHub server-to-server token"),
        ("github_pat_", "GitHub fine-grained token"),
        ("sk-ant-", "Anthropic API key"),
        ("sk-proj-", "OpenAI project API key"),
        ("sk-live-", "Live secret key"),
        ("xoxb-", "Slack bot token"),
        ("xoxp-", "Slack user token"),
    ] {
        if text.contains(prefix) {
            hits.push(format!("{label} prefix '{prefix}' detected"));
        }
    }

    // Generic sk-<20+ alnum> key check.
    if has_prefixed_token(text, "sk-", 20) {
        hits.push("Generic secret key 'sk-...' detected".to_owned());
    }

    // Authorization: Bearer <non-placeholder>
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("authorization:") {
            let rest = line[pos + "authorization:".len()..].trim();
            if let Some(bearer) = rest
                .strip_prefix("Bearer ")
                .or_else(|| rest.strip_prefix("bearer "))
            {
                let val = bearer.split_whitespace().next().unwrap_or("");
                if !val.is_empty() && !is_placeholder(val) {
                    hits.push("Bearer token header value detected".to_owned());
                }
            }
        }
    }

    // Credential assignment checks (API_KEY=, SECRET=, TOKEN=, PASSWORD=).
    for line in text.lines() {
        if let Some((lhs, rhs)) = line.split_once('=') {
            let key = lhs
                .split_whitespace()
                .last()
                .unwrap_or("")
                .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .to_ascii_uppercase();
            if matches!(key.as_str(), "API_KEY" | "SECRET" | "TOKEN" | "PASSWORD") {
                let val = rhs.trim().trim_matches(|c| c == '"' || c == '\'');
                if !val.is_empty() && !is_placeholder(val) {
                    hits.push(format!("Credential assignment '{key}=' detected"));
                }
            }
        }
    }

    // Non-example email address check.
    for token in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '<' | '>' | '(' | ')' | '[' | ']' | '"' | '\'' | ',' | ';'
            )
    }) {
        if !token.contains('@') {
            continue;
        }
        let cleaned = token.trim_matches(|c: char| c == '.' || c == ':');
        let Some((local, domain)) = cleaned.split_once('@') else {
            continue;
        };
        if local.is_empty() || domain.is_empty() || !domain.contains('.') || domain.contains('@') {
            continue;
        }
        let lower_full = cleaned.to_ascii_lowercase();
        let lower_domain = domain.to_ascii_lowercase();
        if ALLOWED_EMAIL_EXACT.contains(&lower_full.as_str())
            || ALLOWED_EMAIL_DOMAINS
                .iter()
                .any(|d| lower_domain == *d || lower_domain.ends_with(&format!(".{d}")))
        {
            continue;
        }
        if !local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
        {
            continue;
        }
        hits.push(format!(
            "Non-example email address detected (domain '{lower_domain}')"
        ));
    }

    hits
}

fn has_prefixed_token(text: &str, prefix: &str, min_tail: usize) -> bool {
    let mut start = 0;
    while let Some(pos) = text[start..].find(prefix) {
        let abs = start + pos;
        let prev_ok = abs == 0
            || !text[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if prev_ok {
            let tail = &text[abs + prefix.len()..];
            let count = tail
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
                .count();
            if count >= min_tail {
                return true;
            }
        }
        start = abs + prefix.len();
    }
    false
}

fn is_placeholder(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    (val.starts_with('<') && val.ends_with('>'))
        || lower.starts_with("redacted")
        || lower.starts_with("your_")
        || lower.starts_with("example")
        || lower.starts_with("placeholder")
        || lower.bytes().all(|b| b == b'x' || b == b'*')
}

/// Replace local repository and home paths with `<REPO>` and `<HOME>`.
pub fn redact_local_paths(text: &str, repo: &Path) -> (String, usize) {
    let mut pairs: Vec<(String, &'static str)> = Vec::new();
    if let Ok(canon) = fs::canonicalize(repo) {
        let s = canon.to_string_lossy().into_owned();
        if s.len() > 1 {
            pairs.push((s, "<REPO>"));
        }
    }
    let raw_repo = repo.to_string_lossy().into_owned();
    if raw_repo.len() > 1 && !pairs.iter().any(|(p, _)| p == &raw_repo) {
        pairs.push((raw_repo, "<REPO>"));
    }
    if let Ok(home) = env::var("HOME")
        && home.len() > 1
    {
        pairs.push((home, "<HOME>"));
    }
    // Replace longest paths first so <REPO> wins over <HOME>.
    pairs.sort_by_key(|a| std::cmp::Reverse(a.0.len()));

    let mut out = text.to_owned();
    let mut count = 0usize;
    for (needle, replacement) in pairs {
        if out.contains(&needle) {
            let matches = out.matches(&needle).count();
            out = out.replace(&needle, replacement);
            count += matches;
        }
    }
    (out, count)
}

/// Return a compact JSON schema guide (`<= 2 KiB`) for `bug` or `feature`.
pub fn report_schema(kind: &str) -> Result<String, String> {
    match kind {
        "bug" => Ok(format!(
            "{{\n  \"schema\": \"{BUG_SCHEMA}\",\n  \"required\": [\"title\", \"surface\", \"symptom_kind\", \"os\", \"steps\", \"expected\", \"actual\"],\n  \"optional\": [\"crate\", \"diagnostics\", \"version\", \"git_head\"],\n  \"enums\": {{\n    \"surface\": [\"cli\", \"tui\", \"gui\", \"web\", \"mobile\", \"tablet\", \"tv\", \"docs\"],\n    \"symptom_kind\": [\"crash\", \"wrong-result\", \"regression\", \"doc-or-spec-defect\", \"security-policy\"]\n  }},\n  \"limits\": {{ \"title_max_chars\": {MAX_TITLE_CHARS}, \"body_max_chars\": {MAX_BODY_CHARS}, \"input_max_bytes\": {MAX_INPUT_BYTES} }}\n}}\n"
        )),
        "feature" => Ok(format!(
            "{{\n  \"schema\": \"{FEATURE_SCHEMA}\",\n  \"required\": [\"title\", \"surface\", \"problem\", \"proposal\", \"license_impact\", \"acceptance_criteria\"],\n  \"optional\": [\"crate\", \"target_release\", \"track\", \"version\", \"git_head\"],\n  \"enums\": {{\n    \"surface\": [\"cli\", \"tui\", \"gui\", \"web\", \"mobile\", \"tablet\", \"tv\", \"docs\"],\n    \"target_release\": [\"v0.1.0\", \"v0.2.0\", \"v0.3.0\", \"v0.4.0\"]\n  }},\n  \"limits\": {{ \"title_max_chars\": {MAX_TITLE_CHARS}, \"body_max_chars\": {MAX_BODY_CHARS}, \"input_max_bytes\": {MAX_INPUT_BYTES} }}\n}}\n"
        )),
        other => Err(format!(
            "unknown report kind '{other}'. Expected 'bug' or 'feature'."
        )),
    }
}

/// Scaffold a read-only JSON skeleton with safe host and repository metadata.
pub fn prepare_report(
    repo: &Path,
    kind: &str,
    surface: Option<&str>,
    crate_scope: Option<&str>,
) -> Result<String, String> {
    let chosen_surface = surface.unwrap_or("cli");
    if !ALLOWED_SURFACES.contains(&chosen_surface) {
        return Err(format!(
            "invalid --surface '{chosen_surface}'. Allowed: {}.",
            ALLOWED_SURFACES.join(", ")
        ));
    }

    let version = fs::read_to_string(repo.join("VERSION"))
        .map(|s| s.trim().to_owned())
        .unwrap_or_else(|_| "unknown".to_owned());
    let git_head = git_output(repo, &["rev-parse", "--short=12", "HEAD"])
        .map(|s| s.trim().to_owned())
        .unwrap_or_else(|_| "unknown".to_owned());
    let os_desc = format!("{} {}", env::consts::OS, env::consts::ARCH);

    let mut obj = JsonValue::empty_object();
    match kind {
        "bug" => {
            obj.set("schema", JsonValue::String(BUG_SCHEMA.to_owned()));
            obj.set(
                "title",
                JsonValue::String("TODO: short one-line defect summary".to_owned()),
            );
            obj.set("surface", JsonValue::String(chosen_surface.to_owned()));
            obj.set("symptom_kind", JsonValue::String("wrong-result".to_owned()));
            obj.set("os", JsonValue::String(os_desc));
            obj.set("version", JsonValue::String(version));
            obj.set("git_head", JsonValue::String(git_head));
            obj.set(
                "crate",
                JsonValue::String(crate_scope.unwrap_or("srx-flow").to_owned()),
            );
            obj.set(
                "steps",
                JsonValue::Array(vec![JsonValue::String(
                    "TODO: step-by-step reproduction".to_owned(),
                )]),
            );
            obj.set(
                "expected",
                JsonValue::String("TODO: expected behavior".to_owned()),
            );
            obj.set(
                "actual",
                JsonValue::String("TODO: actual behavior".to_owned()),
            );
            obj.set("diagnostics", JsonValue::String(String::new()));
            obj.set(
                "srx_flow_version",
                JsonValue::String(env!("CARGO_PKG_VERSION").to_owned()),
            );
        }
        "feature" => {
            obj.set("schema", JsonValue::String(FEATURE_SCHEMA.to_owned()));
            obj.set(
                "title",
                JsonValue::String("TODO: short one-line enhancement summary".to_owned()),
            );
            obj.set("surface", JsonValue::String(chosen_surface.to_owned()));
            obj.set("target_release", JsonValue::String("v0.1.0".to_owned()));
            obj.set("version", JsonValue::String(version));
            obj.set("git_head", JsonValue::String(git_head));
            obj.set(
                "crate",
                JsonValue::String(crate_scope.unwrap_or("srx-flow").to_owned()),
            );
            obj.set("track", JsonValue::String(String::new()));
            obj.set(
                "problem",
                JsonValue::String("TODO: developer problem statement".to_owned()),
            );
            obj.set(
                "proposal",
                JsonValue::String("TODO: pure-Rust proposal".to_owned()),
            );
            obj.set(
                "license_impact",
                JsonValue::String("Zero new crates (MIT std-only)".to_owned()),
            );
            obj.set(
                "acceptance_criteria",
                JsonValue::Array(vec![JsonValue::String(
                    "TODO: verifiable pass criteria".to_owned(),
                )]),
            );
            obj.set(
                "srx_flow_version",
                JsonValue::String(env!("CARGO_PKG_VERSION").to_owned()),
            );
        }
        other => {
            return Err(format!(
                "unknown report kind '{other}'. Expected 'bug' or 'feature'."
            ));
        }
    }
    Ok(obj.to_pretty_string())
}

fn require_non_empty_field(
    val: &JsonValue,
    key: &str,
    repo: &Path,
    redactions: &mut usize,
) -> Result<String, String> {
    let raw = val
        .get_str(key)
        .ok_or_else(|| format!("missing required string field '{key}'."))?
        .trim();
    if raw.is_empty() {
        return Err(format!("field '{key}' cannot be empty."));
    }
    if raw.contains("TODO:") {
        return Err(format!(
            "field '{key}' still contains a 'TODO:' placeholder."
        ));
    }
    let (clean, count) = redact_local_paths(raw, repo);
    *redactions += count;
    Ok(clean)
}

fn optional_field(val: &JsonValue, key: &str, repo: &Path, redactions: &mut usize) -> String {
    let raw = val.get_str(key).unwrap_or("").trim();
    if raw.is_empty() {
        return String::new();
    }
    let (clean, count) = redact_local_paths(raw, repo);
    *redactions += count;
    clean
}

fn require_string_list(
    val: &JsonValue,
    key: &str,
    repo: &Path,
    redactions: &mut usize,
) -> Result<Vec<String>, String> {
    let arr = val
        .get_array(key)
        .ok_or_else(|| format!("missing required array field '{key}'."))?;
    if arr.is_empty() {
        return Err(format!("field '{key}' must contain at least one item."));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let raw = item
            .as_str()
            .ok_or_else(|| format!("field '{key}[{idx}]' must be a string."))?
            .trim();
        if raw.is_empty() {
            return Err(format!("field '{key}[{idx}]' cannot be empty."));
        }
        if raw.contains("TODO:") {
            return Err(format!(
                "field '{key}[{idx}]' still contains a 'TODO:' placeholder."
            ));
        }
        let (clean, count) = redact_local_paths(raw, repo);
        *redactions += count;
        out.push(clean);
    }
    Ok(out)
}

/// Validate, redact local paths, scan for secret residue, and render deterministic Markdown.
pub fn validate_report(repo: &Path, raw_json: &str) -> Result<ValidatedReport, String> {
    if raw_json.len() > MAX_INPUT_BYTES {
        return Err(format!(
            "report JSON exceeds MAX_INPUT_BYTES ({MAX_INPUT_BYTES})."
        ));
    }
    let root = parse_json(raw_json)?;
    let schema = root
        .get_str("schema")
        .ok_or_else(|| "missing required 'schema' field.".to_owned())?;

    let mut redactions = 0usize;
    let mut warnings = Vec::new();

    let title_raw = require_non_empty_field(&root, "title", repo, &mut redactions)?;
    if title_raw.contains('\n') || title_raw.contains('\r') {
        return Err("field 'title' must be a single line.".to_owned());
    }
    if title_raw.chars().count() > MAX_TITLE_CHARS {
        return Err(format!(
            "field 'title' exceeds {MAX_TITLE_CHARS} characters."
        ));
    }

    let surface = require_non_empty_field(&root, "surface", repo, &mut redactions)?;
    if !ALLOWED_SURFACES.contains(&surface.as_str()) {
        return Err(format!(
            "invalid 'surface' value '{surface}'. Allowed: {}.",
            ALLOWED_SURFACES.join(", ")
        ));
    }

    let crate_scope = optional_field(&root, "crate", repo, &mut redactions);
    let version = optional_field(&root, "version", repo, &mut redactions);
    let git_head = optional_field(&root, "git_head", repo, &mut redactions);

    let (kind, title, labels, body) = match schema {
        BUG_SCHEMA => {
            let symptom = require_non_empty_field(&root, "symptom_kind", repo, &mut redactions)?;
            if !ALLOWED_SYMPTOMS.contains(&symptom.as_str()) {
                return Err(format!(
                    "invalid 'symptom_kind' value '{symptom}'. Allowed: {}.",
                    ALLOWED_SYMPTOMS.join(", ")
                ));
            }
            if symptom == "security-policy" {
                warnings.push(
                    "Security vulnerabilities must follow SECURITY.md instead of public GitHub issues."
                        .to_owned(),
                );
            }
            let os = require_non_empty_field(&root, "os", repo, &mut redactions)?;
            let steps = require_string_list(&root, "steps", repo, &mut redactions)?;
            let expected = require_non_empty_field(&root, "expected", repo, &mut redactions)?;
            let actual = require_non_empty_field(&root, "actual", repo, &mut redactions)?;
            let diagnostics = optional_field(&root, "diagnostics", repo, &mut redactions);

            let full_title = if title_raw.starts_with("[bug]:") {
                title_raw.clone()
            } else {
                format!("[bug]: {title_raw}")
            };

            let mut md = String::new();
            md.push_str("### Surface\n\n");
            md.push_str(&format!("{surface}\n\n"));
            md.push_str("### Symptom Kind\n\n");
            md.push_str(&format!("`{symptom}`\n\n"));
            md.push_str("### Operating System and Version\n\n");
            md.push_str(&format!("{os}\n\n"));
            if !crate_scope.is_empty() || !version.is_empty() || !git_head.is_empty() {
                md.push_str("### Environment\n\n");
                if !crate_scope.is_empty() {
                    md.push_str(&format!("* Crate: `{crate_scope}`\n"));
                }
                if !version.is_empty() {
                    md.push_str(&format!("* Version: `{version}`\n"));
                }
                if !git_head.is_empty() {
                    md.push_str(&format!("* Git HEAD: `{git_head}`\n"));
                }
                md.push('\n');
            }
            md.push_str("### Steps to Reproduce\n\n");
            for (idx, step) in steps.iter().enumerate() {
                md.push_str(&format!("{}. {step}\n", idx + 1));
            }
            md.push_str("\n### Expected Behavior\n\n");
            md.push_str(&format!("{expected}\n\n"));
            md.push_str("### Actual Behavior\n\n");
            md.push_str(&format!("{actual}\n\n"));
            if !diagnostics.is_empty() {
                md.push_str("### Sanitized Diagnostics\n\n");
                md.push_str(&format!("```text\n{diagnostics}\n```\n\n"));
            }
            md.push_str("<!-- sharbh-report:v1 kind=bug -->\n");
            ("bug".to_owned(), full_title, vec!["bug".to_owned()], md)
        }
        FEATURE_SCHEMA => {
            let problem = require_non_empty_field(&root, "problem", repo, &mut redactions)?;
            let proposal = require_non_empty_field(&root, "proposal", repo, &mut redactions)?;
            let license_impact =
                require_non_empty_field(&root, "license_impact", repo, &mut redactions)?;
            let criteria =
                require_string_list(&root, "acceptance_criteria", repo, &mut redactions)?;
            let target_release = optional_field(&root, "target_release", repo, &mut redactions);
            if !target_release.is_empty() && !ALLOWED_RELEASES.contains(&target_release.as_str()) {
                return Err(format!(
                    "invalid 'target_release' value '{target_release}'. Allowed: {}.",
                    ALLOWED_RELEASES.join(", ")
                ));
            }
            let track = optional_field(&root, "track", repo, &mut redactions);

            let full_title = if title_raw.starts_with("[feature]:") {
                title_raw.clone()
            } else {
                format!("[feature]: {title_raw}")
            };

            let mut md = String::new();
            md.push_str("### Surface\n\n");
            md.push_str(&format!("{surface}\n\n"));
            if !crate_scope.is_empty() || !target_release.is_empty() || !track.is_empty() {
                md.push_str("### Scope\n\n");
                if !crate_scope.is_empty() {
                    md.push_str(&format!("* Crate: `{crate_scope}`\n"));
                }
                if !target_release.is_empty() {
                    md.push_str(&format!("* Target release: `{target_release}`\n"));
                }
                if !track.is_empty() {
                    md.push_str(&format!("* Related track or spec: {track}\n"));
                }
                md.push('\n');
            }
            md.push_str("### Problem Statement\n\n");
            md.push_str(&format!("{problem}\n\n"));
            md.push_str("### Pure-Rust Proposal\n\n");
            md.push_str(&format!("{proposal}\n\n"));
            md.push_str("### Acceptance Criteria\n\n");
            for item in &criteria {
                md.push_str(&format!("* {item}\n"));
            }
            md.push_str("\n### License and Security Impact\n\n");
            md.push_str(&format!("{license_impact}\n\n"));
            md.push_str("<!-- sharbh-report:v1 kind=feature -->\n");
            (
                "feature".to_owned(),
                full_title,
                vec!["enhancement".to_owned()],
                md,
            )
        }
        other => {
            return Err(format!(
                "unsupported schema '{other}'. Expected '{BUG_SCHEMA}' or '{FEATURE_SCHEMA}'."
            ));
        }
    };

    if body.chars().count() > MAX_BODY_CHARS {
        return Err(format!(
            "rendered report body exceeds {MAX_BODY_CHARS} characters."
        ));
    }

    let secret_hits = scan_secret_residue(&format!("{title}\n{body}"));
    if !secret_hits.is_empty() {
        return Err(format!("SECRET_RESIDUE: {}", secret_hits.join("; ")));
    }

    let body_sha256 = sha256_hex(body.as_bytes())?;
    Ok(ValidatedReport {
        kind,
        title,
        surface,
        labels,
        rendered_body: body,
        body_sha256,
        redactions,
        warnings,
    })
}

/// Format a validated report as structured JSON for `--json` previews.
pub fn validated_to_json(report: &ValidatedReport) -> String {
    let mut obj = JsonValue::empty_object();
    obj.set("kind", JsonValue::String(report.kind.clone()));
    obj.set("title", JsonValue::String(report.title.clone()));
    obj.set("surface", JsonValue::String(report.surface.clone()));
    obj.set(
        "labels",
        JsonValue::Array(
            report
                .labels
                .iter()
                .map(|l| JsonValue::String(l.clone()))
                .collect(),
        ),
    );
    obj.set("body_sha256", JsonValue::String(report.body_sha256.clone()));
    obj.set("redactions", JsonValue::Int(report.redactions as i64));
    obj.set(
        "warnings",
        JsonValue::Array(
            report
                .warnings
                .iter()
                .map(|w| JsonValue::String(w.clone()))
                .collect(),
        ),
    );
    obj.set(
        "rendered_body",
        JsonValue::String(report.rendered_body.clone()),
    );
    obj.to_pretty_string()
}

/// File a validated report either as an offline sanitized bundle or via `gh issue create`.
pub fn file_report(
    repo: &Path,
    raw_json: &str,
    confirm_sha256: &str,
    target_repo: Option<&str>,
    offline_out: Option<&Path>,
) -> Result<String, String> {
    let report = validate_report(repo, raw_json)?;
    let supplied = confirm_sha256.trim().to_ascii_lowercase();
    if supplied != report.body_sha256 {
        return Err(format!(
            "SHA-256 mismatch: supplied '{supplied}', expected '{}'. Run `srx-flow report validate --dry-run --json` and confirm the rendered body.",
            report.body_sha256
        ));
    }

    if let Some(out_path) = offline_out {
        let short = &report.body_sha256[..12];
        let (md_path, json_path) = if out_path.extension().and_then(|e| e.to_str()) == Some("md") {
            let parent = out_path.parent().unwrap_or_else(|| Path::new("."));
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
            (out_path.to_path_buf(), out_path.with_extension("json"))
        } else {
            fs::create_dir_all(out_path)
                .map_err(|e| format!("failed to create {}: {e}", out_path.display()))?;
            (
                out_path.join(format!("report-{short}.md")),
                out_path.join(format!("report-{short}.json")),
            )
        };
        let md_full = format!("# {}\n\n{}", report.title, report.rendered_body);
        fs::write(&md_path, md_full)
            .map_err(|e| format!("failed to write {}: {e}", md_path.display()))?;
        fs::write(&json_path, validated_to_json(&report))
            .map_err(|e| format!("failed to write {}: {e}", json_path.display()))?;
        return Ok(format!(
            "OK: wrote offline sanitized bundle:\n  markdown: {}\n  json: {}\n  body_sha256: {}",
            md_path.display(),
            json_path.display(),
            report.body_sha256
        ));
    }

    if report.warnings.iter().any(|w| w.contains("SECURITY.md")) {
        return Err(
            "Security-policy reports cannot be filed publicly via GitHub issues. Follow SECURITY.md or export with --offline-out."
                .to_owned(),
        );
    }

    let target = resolve_target_repo(repo, target_repo)?;

    // Check open duplicates before creating a new issue.
    if let Ok(dup_out) = Command::new("gh")
        .args([
            "issue",
            "list",
            "--repo",
            &target,
            "--state",
            "open",
            "--search",
            &report.title,
            "--json",
            "number,title,url",
            "--limit",
            "5",
        ])
        .output()
        && dup_out.status.success()
    {
        let raw_dups = String::from_utf8_lossy(&dup_out.stdout);
        if let Ok(JsonValue::Array(items)) = parse_json(&raw_dups) {
            for item in items {
                if item
                    .get_str("title")
                    .is_some_and(|t| t.eq_ignore_ascii_case(&report.title))
                {
                    let url = item.get_str("url").unwrap_or("-");
                    let num = item.get_u64("number").unwrap_or(0);
                    return Err(format!(
                        "Duplicate open issue found: #{num} ({url}). Add details there instead of filing a duplicate."
                    ));
                }
            }
        }
    }

    let ts = now_epoch_secs();
    let pid = std::process::id();
    let body_file = env::temp_dir().join(format!("srx-report-{pid}-{ts}.md"));
    fs::write(&body_file, &report.rendered_body)
        .map_err(|e| format!("failed to write temporary body file: {e}"))?;

    let mut args = vec![
        "issue".to_owned(),
        "create".to_owned(),
        "--repo".to_owned(),
        target.clone(),
        "--title".to_owned(),
        report.title.clone(),
        "--body-file".to_owned(),
        body_file.to_string_lossy().into_owned(),
    ];
    for label in &report.labels {
        args.push("--label".to_owned());
        args.push(label.clone());
    }

    let result = Command::new("gh").args(&args).output();
    let _ = fs::remove_file(&body_file);

    let out = result.map_err(|e| {
        format!("failed to run 'gh' CLI: {e}. Install gh or pass --offline-out <dir>.")
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(format!("gh issue create failed for {target}: {err}"));
    }
    let url = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    Ok(format!(
        "OK: filed {} issue ({url}) body_sha256={}",
        report.kind, report.body_sha256
    ))
}
