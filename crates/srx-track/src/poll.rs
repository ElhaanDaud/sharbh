use crate::extract::{clean_inline_markdown, sanitize_cell};
use crate::json::JsonValue;
use crate::model::{
    CACHE_REL_PATH, CandidateItem, ItemKind, ItemOrigin, ItemStatus, Ledger, PollCache, PollTier,
    current_epoch_secs,
};
use std::env;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct PollOptions {
    pub tier: TierFilter,
    pub slug: Option<String>,
    pub limit: usize,
    pub min_reactions: u64,
    pub offline: bool,
    pub fetch_submodules: bool,
    pub dry_run: bool,
}

impl Default for PollOptions {
    fn default() -> Self {
        Self {
            tier: TierFilter::All,
            slug: None,
            limit: 60,
            min_reactions: 5,
            offline: false,
            fetch_submodules: false,
            dry_run: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierFilter {
    All,
    Tier1,
    Tier2,
    Tier3,
    Tier4,
}

impl TierFilter {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "" => Ok(Self::All),
            "tier1" | "tier1-submodule" => Ok(Self::Tier1),
            "tier2" | "tier2-supersede" => Ok(Self::Tier2),
            "tier3" | "tier3-foundation" => Ok(Self::Tier3),
            "tier4" | "tier4-interop" => Ok(Self::Tier4),
            other => Err(format!("unknown tier filter: {other}")),
        }
    }

    fn matches(self, tier: PollTier) -> bool {
        match self {
            Self::All => tier != PollTier::None,
            Self::Tier1 => tier == PollTier::Tier1Submodule,
            Self::Tier2 => tier == PollTier::Tier2Supersede,
            Self::Tier3 => tier == PollTier::Tier3Foundation,
            Self::Tier4 => tier == PollTier::Tier4Interop,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PollReport {
    pub submodules_checked: usize,
    pub repos_polled: usize,
    pub cache_hits_304: usize,
    pub new_features: usize,
    pub new_pain_points: usize,
    pub new_requests: usize,
    pub rate_limit_remaining: Option<u64>,
    pub warnings: Vec<String>,
}

enum HttpResponse {
    NotModified,
    Ok {
        body: String,
        etag: Option<String>,
        rate_remaining: Option<u64>,
    },
    NotFound,
    Error(String),
}

enum Transport {
    Curl { token: Option<String> },
    GhCli,
}

pub fn poll_into_ledger(
    root: &Path,
    ledger: &mut Ledger,
    opts: &PollOptions,
    today: &str,
) -> Result<PollReport, String> {
    let mut report = PollReport::default();
    let cache_path = root.join(CACHE_REL_PATH);
    let mut cache = PollCache::load_from_path(&cache_path);
    let now_epoch = current_epoch_secs();

    // 1. Inspect local git submodules (works offline).
    let sub_indices: Vec<usize> = ledger
        .sources
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s.local_checkout.is_some()
                && opts.slug.as_deref().is_none_or(|want| want == s.slug)
                && matches!(opts.tier, TierFilter::All | TierFilter::Tier1)
        })
        .map(|(idx, _)| idx)
        .collect();

    for idx in sub_indices {
        let Some(local_rel) = ledger.sources[idx].local_checkout.clone() else {
            continue;
        };
        let sub_dir = root.join(&local_rel);
        if !sub_dir.join(".git").exists() {
            continue;
        }
        report.submodules_checked += 1;

        let target_ref = if opts.fetch_submodules && !opts.offline {
            match Command::new("git")
                .args([
                    "-C",
                    &sub_dir.to_string_lossy(),
                    "fetch",
                    "--tags",
                    "--quiet",
                ])
                .output()
            {
                Ok(out) if out.status.success() => "FETCH_HEAD",
                Ok(out) => {
                    let msg = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                    report
                        .warnings
                        .push(format!("git fetch failed for {local_rel}: {msg}"));
                    "HEAD"
                }
                Err(e) => {
                    report
                        .warnings
                        .push(format!("git fetch spawn failed for {local_rel}: {e}"));
                    "HEAD"
                }
            }
        } else {
            "HEAD"
        };

        let Some(new_sha) =
            git_rev_parse(&sub_dir, target_ref).or_else(|| git_rev_parse(&sub_dir, "HEAD"))
        else {
            report
                .warnings
                .push(format!("unable to resolve HEAD for submodule {local_rel}"));
            continue;
        };

        let old_sha = ledger.sources[idx].last_checked_ref.clone();
        if let Some(prev) = old_sha
            && prev != new_sha
        {
            let commits = git_log_range(&sub_dir, &prev, &new_sha);
            let slug = ledger.sources[idx].slug.clone();
            let name = ledger.sources[idx].name.clone();
            let verdict = ledger.sources[idx].verdict.clone();
            let repo = ledger.sources[idx].upstream_repo.clone();
            for (sha, date, subject) in commits {
                if let Some((kind, title)) = classify_commit(&subject) {
                    let origin_ref = match &repo {
                        Some(r) => format!("https://github.com/{r}/commit/{sha}"),
                        None => format!("{local_rel}@{sha}"),
                    };
                    let cand = CandidateItem {
                        kind,
                        source_slug: slug.clone(),
                        source_name: name.clone(),
                        verdict: verdict.clone(),
                        domain: infer_domain_from_text(&title),
                        title: sanitize_cell(&title, 90),
                        summary: sanitize_cell(
                            &format!("Submodule commit ({date}): {subject}"),
                            180,
                        ),
                        origin: ItemOrigin::SubmoduleCommit,
                        origin_ref,
                        sharbh_owner: infer_owner_from_slug(&slug),
                        sharbh_spec: String::new(),
                        initial_status: ItemStatus::PendingApproval,
                        priority: "high".to_owned(),
                        approved_by: None,
                        decision_note: None,
                    };
                    if ledger.upsert_item(cand, today).is_some() {
                        match kind {
                            ItemKind::Feature => report.new_features += 1,
                            ItemKind::PainPoint => report.new_pain_points += 1,
                            ItemKind::FeatureRequest => report.new_requests += 1,
                            ItemKind::AntiFeature => {}
                        }
                    }
                }
            }
        }
        ledger.sources[idx].last_checked_ref = Some(new_sha);
    }

    // 2. Remote GitHub API polling (skipped when --offline).
    if opts.offline || opts.limit == 0 {
        if !opts.dry_run {
            let _ = cache.save_to_path(&cache_path);
        }
        return Ok(report);
    }

    let transport = select_transport();
    let mut eligible: Vec<usize> = ledger
        .sources
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s.upstream_repo.is_some()
                && opts.tier.matches(s.poll_tier)
                && opts.slug.as_deref().is_none_or(|want| want == s.slug)
        })
        .map(|(idx, _)| idx)
        .collect();

    eligible.sort_by(|&a, &b| {
        let sa = &ledger.sources[a];
        let sb = &ledger.sources[b];
        sa.poll_tier
            .priority_rank()
            .cmp(&sb.poll_tier.priority_rank())
            .then_with(|| {
                sa.last_polled_at
                    .as_deref()
                    .unwrap_or("")
                    .cmp(sb.last_polled_at.as_deref().unwrap_or(""))
            })
            .then_with(|| sa.slug.cmp(&sb.slug))
    });
    eligible.truncate(opts.limit);

    for idx in eligible {
        if let Some(rem) = report.rate_limit_remaining
            && rem < 50
        {
            report.warnings.push(format!(
                "stopped early: GitHub API rate limit remaining is {rem}"
            ));
            break;
        }
        let Some(repo) = ledger.sources[idx].upstream_repo.clone() else {
            continue;
        };
        let slug = ledger.sources[idx].slug.clone();
        let name = ledger.sources[idx].name.clone();
        let verdict = ledger.sources[idx].verdict.clone();
        let tier = ledger.sources[idx].poll_tier;
        let last_tag = ledger.sources[idx].last_release_tag.clone();

        let entry = cache.repos.entry(repo.clone()).or_default();
        report.repos_polled += 1;

        // 2a. Releases
        let rel_url = format!("https://api.github.com/repos/{repo}/releases?per_page=3");
        match http_get(&transport, &rel_url, entry.etag_releases.as_deref()) {
            HttpResponse::NotModified => report.cache_hits_304 += 1,
            HttpResponse::NotFound => {
                report
                    .warnings
                    .push(format!("404/410 for releases on {repo}"));
            }
            HttpResponse::Error(msg) => {
                report.warnings.push(format!("{repo} releases: {msg}"));
            }
            HttpResponse::Ok {
                body,
                etag,
                rate_remaining,
            } => {
                if let Some(rem) = rate_remaining {
                    report.rate_limit_remaining = Some(rem);
                }
                if etag.is_some() {
                    entry.etag_releases = etag;
                }
                if let Ok(JsonValue::Array(releases)) = JsonValue::parse(&body)
                    && let Some(latest) = releases.first()
                {
                    let tag = latest.get_str("tag_name").unwrap_or("").to_owned();
                    let rel_name = latest.get_str("name").unwrap_or(&tag);
                    let html_url = latest.get_str("html_url").unwrap_or("").to_owned();
                    let rel_body = latest.get_str("body").unwrap_or("");
                    if !tag.is_empty() && last_tag.as_deref() != Some(tag.as_str()) {
                        let bullets = extract_release_bullets(rel_body, 5);
                        if bullets.is_empty() {
                            let cand = CandidateItem {
                                kind: ItemKind::Feature,
                                source_slug: slug.clone(),
                                source_name: name.clone(),
                                verdict: verdict.clone(),
                                domain: infer_domain_from_text(rel_name),
                                title: sanitize_cell(&format!("Release {tag}: {rel_name}"), 90),
                                summary: sanitize_cell(
                                    &format!("Upstream release {tag} on {repo}."),
                                    180,
                                ),
                                origin: ItemOrigin::UpstreamRelease,
                                origin_ref: html_url.clone(),
                                sharbh_owner: infer_owner_from_slug(&slug),
                                sharbh_spec: String::new(),
                                initial_status: ItemStatus::PendingApproval,
                                priority: tier_priority(tier),
                                approved_by: None,
                                decision_note: None,
                            };
                            if ledger.upsert_item(cand, today).is_some() {
                                report.new_features += 1;
                            }
                        } else {
                            for b in bullets {
                                let cand = CandidateItem {
                                    kind: ItemKind::Feature,
                                    source_slug: slug.clone(),
                                    source_name: name.clone(),
                                    verdict: verdict.clone(),
                                    domain: infer_domain_from_text(&b),
                                    title: sanitize_cell(&format!("[{tag}] {b}"), 90),
                                    summary: sanitize_cell(&b, 180),
                                    origin: ItemOrigin::UpstreamRelease,
                                    origin_ref: html_url.clone(),
                                    sharbh_owner: infer_owner_from_slug(&slug),
                                    sharbh_spec: String::new(),
                                    initial_status: ItemStatus::PendingApproval,
                                    priority: tier_priority(tier),
                                    approved_by: None,
                                    decision_note: None,
                                };
                                if ledger.upsert_item(cand, today).is_some() {
                                    report.new_features += 1;
                                }
                            }
                        }
                        ledger.sources[idx].last_release_tag = Some(tag);
                    }
                }
            }
        }

        // 2b. Enhancement issues -> feature requests
        let req_url = format!(
            "https://api.github.com/repos/{repo}/issues?state=open&labels=enhancement&sort=reactions-%2B1&direction=desc&per_page=5"
        );
        match http_get(&transport, &req_url, entry.etag_issues_req.as_deref()) {
            HttpResponse::NotModified => report.cache_hits_304 += 1,
            HttpResponse::NotFound => {}
            HttpResponse::Error(msg) => {
                report.warnings.push(format!("{repo} enhancements: {msg}"));
            }
            HttpResponse::Ok {
                body,
                etag,
                rate_remaining,
            } => {
                if let Some(rem) = rate_remaining {
                    report.rate_limit_remaining = Some(rem);
                }
                if etag.is_some() {
                    entry.etag_issues_req = etag;
                }
                let added = ingest_issues(
                    &body,
                    ItemKind::FeatureRequest,
                    &slug,
                    &name,
                    &verdict,
                    tier,
                    opts.min_reactions,
                    ledger,
                    today,
                );
                report.new_requests += added;
            }
        }

        // 2c. Bug issues -> pain points
        let pain_url = format!(
            "https://api.github.com/repos/{repo}/issues?state=open&labels=bug&sort=reactions-%2B1&direction=desc&per_page=5"
        );
        match http_get(&transport, &pain_url, entry.etag_issues_pain.as_deref()) {
            HttpResponse::NotModified => report.cache_hits_304 += 1,
            HttpResponse::NotFound => {}
            HttpResponse::Error(msg) => {
                report.warnings.push(format!("{repo} bugs: {msg}"));
            }
            HttpResponse::Ok {
                body,
                etag,
                rate_remaining,
            } => {
                if let Some(rem) = rate_remaining {
                    report.rate_limit_remaining = Some(rem);
                }
                if etag.is_some() {
                    entry.etag_issues_pain = etag;
                }
                let added = ingest_issues(
                    &body,
                    ItemKind::PainPoint,
                    &slug,
                    &name,
                    &verdict,
                    tier,
                    opts.min_reactions,
                    ledger,
                    today,
                );
                report.new_pain_points += added;
            }
        }

        entry.last_polled_epoch = now_epoch;
        ledger.sources[idx].last_polled_at = Some(today.to_owned());
    }

    if !opts.dry_run {
        cache.save_to_path(&cache_path)?;
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn ingest_issues(
    body: &str,
    kind: ItemKind,
    slug: &str,
    name: &str,
    verdict: &str,
    tier: PollTier,
    min_reactions: u64,
    ledger: &mut Ledger,
    today: &str,
) -> usize {
    let Ok(JsonValue::Array(issues)) = JsonValue::parse(body) else {
        return 0;
    };
    let mut added = 0usize;
    for issue in issues {
        // Skip pull requests returned by the /issues endpoint.
        if issue.get("pull_request").is_some() {
            continue;
        }
        let reactions = issue
            .get("reactions")
            .and_then(|r| r.get_u64("total_count"))
            .unwrap_or(0);
        if reactions < min_reactions {
            continue;
        }
        let number = issue.get_u64("number").unwrap_or(0);
        let title_raw = issue.get_str("title").unwrap_or("").trim();
        let html_url = issue.get_str("html_url").unwrap_or("").to_owned();
        if title_raw.is_empty() {
            continue;
        }
        let cand = CandidateItem {
            kind,
            source_slug: slug.to_owned(),
            source_name: name.to_owned(),
            verdict: verdict.to_owned(),
            domain: infer_domain_from_text(title_raw),
            title: sanitize_cell(&format!("#{number}: {title_raw}"), 90),
            summary: sanitize_cell(
                &format!("Open upstream issue ({reactions} reactions): {title_raw}"),
                180,
            ),
            origin: ItemOrigin::UpstreamIssue,
            origin_ref: html_url,
            sharbh_owner: infer_owner_from_slug(slug),
            sharbh_spec: String::new(),
            initial_status: ItemStatus::PendingApproval,
            priority: if reactions >= 25 {
                "high".to_owned()
            } else {
                tier_priority(tier)
            },
            approved_by: None,
            decision_note: None,
        };
        if ledger.upsert_item(cand, today).is_some() {
            added += 1;
        }
    }
    added
}

fn select_transport() -> Transport {
    let token = env::var("GITHUB_TOKEN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| env::var("GH_TOKEN").ok().filter(|s| !s.trim().is_empty()));
    if token.is_some() {
        return Transport::Curl { token };
    }
    let gh_ok = Command::new("gh")
        .args(["auth", "status"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if gh_ok {
        Transport::GhCli
    } else {
        Transport::Curl { token: None }
    }
}

fn http_get(transport: &Transport, url: &str, etag: Option<&str>) -> HttpResponse {
    match transport {
        Transport::Curl { token } => curl_get(url, token.as_deref(), etag),
        Transport::GhCli => gh_get(url, etag),
    }
}

fn curl_get(url: &str, token: Option<&str>, etag: Option<&str>) -> HttpResponse {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "-i",
        "--max-time",
        "20",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
        "-H",
        "User-Agent: sharbh-srx-track",
    ]);
    if let Some(tok) = token {
        cmd.arg("-H").arg(format!("Authorization: Bearer {tok}"));
    }
    if let Some(tag) = etag {
        cmd.arg("-H").arg(format!("If-None-Match: {tag}"));
    }
    cmd.arg(url);

    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return HttpResponse::Error(format!("curl failed to start: {e}")),
    };
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return HttpResponse::Error(err);
    }
    parse_raw_http_response(&String::from_utf8_lossy(&output.stdout))
}

fn gh_get(url: &str, etag: Option<&str>) -> HttpResponse {
    let path = url.strip_prefix("https://api.github.com/").unwrap_or(url);
    let mut cmd = Command::new("gh");
    cmd.args(["api", "-i", path]);
    if let Some(tag) = etag {
        cmd.args(["-H", &format!("If-None-Match: {tag}")]);
    }
    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return HttpResponse::Error(format!("gh failed to start: {e}")),
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let resp = parse_raw_http_response(&text);
    if !output.status.success()
        && !matches!(resp, HttpResponse::NotModified | HttpResponse::NotFound)
    {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return HttpResponse::Error(err);
    }
    resp
}

fn parse_raw_http_response(raw: &str) -> HttpResponse {
    let sep = if raw.contains("\r\n\r\n") {
        "\r\n\r\n"
    } else if raw.contains("\n\n") {
        "\n\n"
    } else {
        return HttpResponse::Error("malformed HTTP response".to_owned());
    };
    // Handle possible proxy/redirect header blocks by taking the last HTTP/ block.
    let mut remainder = raw;
    let mut headers = "";
    let mut body = "";
    while let Some((h, b)) = remainder.split_once(sep) {
        if h.starts_with("HTTP/") {
            headers = h;
            body = b;
            if b.starts_with("HTTP/") {
                remainder = b;
                continue;
            }
        }
        break;
    }
    let status_line = headers.lines().next().unwrap_or("");
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);

    if status_code == 304 {
        return HttpResponse::NotModified;
    }
    if status_code == 404 || status_code == 410 {
        return HttpResponse::NotFound;
    }
    if !(200..300).contains(&status_code) {
        return HttpResponse::Error(format!("HTTP {status_code}"));
    }

    let mut etag = None;
    let mut rate_remaining = None;
    for line in headers.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if kl == "etag" {
                etag = Some(val.to_owned());
            } else if kl == "x-ratelimit-remaining" {
                rate_remaining = val.parse::<u64>().ok();
            }
        }
    }
    HttpResponse::Ok {
        body: body.to_owned(),
        etag,
        rate_remaining,
    }
}

fn git_rev_parse(dir: &Path, rev: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["-C", &dir.to_string_lossy(), "rev-parse", rev])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if sha.len() >= 7 { Some(sha) } else { None }
}

fn git_log_range(dir: &Path, old_sha: &str, new_sha: &str) -> Vec<(String, String, String)> {
    let range = format!("{old_sha}..{new_sha}");
    let Ok(out) = Command::new("git")
        .args([
            "-C",
            &dir.to_string_lossy(),
            "log",
            &range,
            "--pretty=format:%H%x1f%ad%x1f%s",
            "--date=short",
            "--no-merges",
            "-n",
            "40",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut commits = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, '\x1f');
        if let (Some(sha), Some(date), Some(subj)) = (parts.next(), parts.next(), parts.next()) {
            commits.push((sha.to_owned(), date.to_owned(), subj.trim().to_owned()));
        }
    }
    commits
}

pub fn classify_commit(subject: &str) -> Option<(ItemKind, String)> {
    let trimmed = subject.trim();
    let lower = trimmed.to_ascii_lowercase();
    for skip in [
        "chore",
        "bump",
        "deps",
        "docs:",
        "doc:",
        "merge ",
        "style:",
        "refactor:",
        "ci:",
        "test:",
        "release ",
    ] {
        if lower.starts_with(skip) {
            return None;
        }
    }
    if lower.starts_with("feat")
        || lower.starts_with("add ")
        || lower.starts_with("support ")
        || lower.starts_with("implement ")
    {
        return Some((ItemKind::Feature, clean_inline_markdown(trimmed)));
    }
    if lower.starts_with("fix")
        || lower.starts_with("perf")
        || lower.contains("crash")
        || lower.contains("hang")
        || lower.contains("leak")
        || lower.contains("memory")
    {
        return Some((ItemKind::PainPoint, clean_inline_markdown(trimmed)));
    }
    None
}

fn extract_release_bullets(body: &str, max_items: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        let rest = if let Some(r) = trimmed.strip_prefix("* ") {
            r
        } else if let Some(r) = trimmed.strip_prefix("- ") {
            r
        } else {
            continue;
        };
        let cleaned = clean_inline_markdown(rest);
        if cleaned.len() >= 12 {
            out.push(cleaned);
            if out.len() >= max_items {
                break;
            }
        }
    }
    out
}

fn infer_domain_from_text(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("terminal") || lower.contains("pty") || lower.contains("osc ") {
        "Terminal and Multiplexer".to_owned()
    } else if lower.contains("editor") || lower.contains("pane") || lower.contains("ui") {
        "Editor and UI".to_owned()
    } else if lower.contains("worktree") || lower.contains("git") || lower.contains("merge") {
        "VCS and Worktrees".to_owned()
    } else if lower.contains("sandbox") || lower.contains("policy") || lower.contains("security") {
        "Security and Sandboxing".to_owned()
    } else if lower.contains("token") || lower.contains("cache") || lower.contains("context") {
        "Token Optimization".to_owned()
    } else if lower.contains("agent") || lower.contains("task") || lower.contains("orchestrat") {
        "Multi-Agent Orchestration".to_owned()
    } else {
        "Ecosystem and Interop".to_owned()
    }
}

fn infer_owner_from_slug(slug: &str) -> String {
    match slug {
        "orca" => "srxd".to_owned(),
        "rscode" => "srx-editor".to_owned(),
        "opencode" => "srx-agent".to_owned(),
        "canario" | "warp" | "waveterm" | "velaterm" | "ghostty" => "srx-pty".to_owned(),
        _ => "unassigned".to_owned(),
    }
}

fn tier_priority(tier: PollTier) -> String {
    match tier {
        PollTier::Tier1Submodule | PollTier::Tier2Supersede => "high".to_owned(),
        PollTier::Tier3Foundation => "medium".to_owned(),
        PollTier::Tier4Interop | PollTier::None => "low".to_owned(),
    }
}
