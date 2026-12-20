use crate::audit::collect_dossier_paths;
use crate::json::JsonValue;
use crate::model::{
    CACHE_REL_PATH, DossierCache, RESEARCH_END, RESEARCH_START, ResearchFacts,
    extract_header_upstream_repo, extract_meta_field, extract_verdict, is_tier1_slug,
    parse_gitmodules, today_iso_date,
};
use crate::queue::TierFilter;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct RefreshOptions {
    pub tier: TierFilter,
    pub slug: Option<String>,
    pub limit: usize,
    pub offline: bool,
    pub write: bool,
    pub dry_run: bool,
}

impl Default for RefreshOptions {
    fn default() -> Self {
        Self {
            tier: TierFilter::All,
            slug: None,
            limit: 0,
            offline: false,
            write: false,
            dry_run: false,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct RefreshReport {
    pub checked: usize,
    pub refreshed_live: usize,
    pub refreshed_local: usize,
    pub refreshed_cache: usize,
    pub cache_hits_304: usize,
    pub files_updated: usize,
    pub warnings: Vec<String>,
}

enum Transport {
    GhCli,
    Curl { token: Option<String> },
}

enum ApiResult {
    NotModified,
    Ok { body: String, etag: Option<String> },
    NotFound,
    Error(String),
}

pub fn refresh_repo(root: &Path, opts: &RefreshOptions) -> Result<RefreshReport, String> {
    let today = today_iso_date();
    let cache_path = root.join(CACHE_REL_PATH);
    let mut cache = DossierCache::load(&cache_path);
    let submodules = parse_gitmodules(&root.join(".gitmodules"));
    let paths = collect_dossier_paths(&root.join("dossiers"))?;

    let transport = if opts.offline {
        None
    } else {
        Some(detect_transport())
    };

    let mut report = RefreshReport::default();

    for path in paths {
        if opts.limit > 0 && report.checked >= opts.limit {
            break;
        }
        let Some(slug) = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if let Some(want) = opts.slug.as_deref()
            && slug != want
        {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let lines: Vec<&str> = text.lines().collect();
        let verdict = extract_verdict(&text).unwrap_or("Unknown");
        let is_cluster = extract_meta_field(&lines, &["Cluster Scope"]).is_some()
            || lines
                .first()
                .is_some_and(|l| l.to_ascii_lowercase().contains("cluster"));
        let matches_tier = match opts.tier {
            TierFilter::All => true,
            TierFilter::Tier1 => is_tier1_slug(&slug),
            TierFilter::Supersede => verdict == "Supersede",
            TierFilter::Foundation => verdict == "Foundation",
            TierFilter::Interop => verdict == "Interop",
            TierFilter::Disqualified => verdict == "Disqualified",
            TierFilter::Clusters => is_cluster,
        };
        if !matches_tier {
            continue;
        }

        let declared_license =
            extract_meta_field(&lines, &["Access & License", "Access and License"])
                .unwrap_or_else(|| "Unknown".to_owned());

        let is_submodule = submodules.contains_key(&slug);
        let upstream_repo = submodules
            .get(&slug)
            .cloned()
            .or_else(|| extract_header_upstream_repo(&lines));

        let mut facts: Option<ResearchFacts> = None;

        if is_submodule {
            let sub_dir = root.join(&slug);
            if sub_dir.join(".git").exists()
                && let Some(local_facts) =
                    inspect_local_submodule(&slug, &sub_dir, upstream_repo.as_deref(), &today)
            {
                report.checked += 1;
                report.refreshed_local += 1;
                cache.repos.insert(
                    upstream_repo
                        .clone()
                        .unwrap_or_else(|| format!("local:{slug}")),
                    local_facts.clone(),
                );
                facts = Some(local_facts);
            }
        }

        if facts.is_none()
            && let Some(repo) = upstream_repo.clone()
        {
            report.checked += 1;
            if opts.offline {
                if let Some(cached) = cache.repos.get(&repo) {
                    report.refreshed_cache += 1;
                    facts = Some(cached.clone());
                }
            } else if let Some(tr) = transport.as_ref() {
                let prev = cache.repos.get(&repo).cloned();
                match fetch_github_facts(tr, &slug, &repo, prev.as_ref(), &today) {
                    Ok((new_facts, was_304)) => {
                        if was_304 {
                            report.cache_hits_304 += 1;
                        } else {
                            report.refreshed_live += 1;
                        }
                        if new_facts.archived {
                            report
                                .warnings
                                .push(format!("{slug}: upstream repo `{repo}` is ARCHIVED"));
                        }
                        if let Some(spdx) = &new_facts.spdx_license
                            && spdx != "NOASSERTION"
                            && !declared_license
                                .to_ascii_lowercase()
                                .contains(&spdx.to_ascii_lowercase())
                            && !declared_license.to_ascii_lowercase().contains("split")
                            && !declared_license.to_ascii_lowercase().contains("dual")
                            && !declared_license.to_ascii_lowercase().contains("mixed")
                        {
                            report.warnings.push(format!(
                                "{slug}: license drift? dossier says `{declared_license}`, GitHub SPDX is `{spdx}`"
                            ));
                        }
                        if let Some(returned_repo) = &new_facts.upstream_repo
                            && !returned_repo.eq_ignore_ascii_case(&repo)
                        {
                            report.warnings.push(format!(
                                "{slug}: repo renamed from `{repo}` to `{returned_repo}`"
                            ));
                        }
                        cache.repos.insert(repo, new_facts.clone());
                        facts = Some(new_facts);
                    }
                    Err(err) => {
                        report.warnings.push(format!("{slug} ({repo}): {err}"));
                        if let Some(cached) = prev {
                            report.refreshed_cache += 1;
                            facts = Some(cached);
                        }
                    }
                }
            }
        }

        if let Some(f) = facts
            && opts.write
        {
            let block = f.render_block();
            if let Some(updated) = upsert_research_block(&text, &block)
                && updated != text
            {
                if !opts.dry_run {
                    fs::write(&path, updated)
                        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
                }
                report.files_updated += 1;
            }
        }
    }

    if !opts.dry_run && !opts.offline {
        cache.save(&cache_path)?;
    }

    Ok(report)
}

/// Insert or idempotently replace `<!-- srx:research:start -->`...`<!-- srx:research:end -->`.
pub fn upsert_research_block(text: &str, block: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let start_idx = lines.iter().position(|l| l.trim() == RESEARCH_START);
    let end_idx = lines.iter().position(|l| l.trim() == RESEARCH_END);

    if let (Some(si), Some(ei)) = (start_idx, end_idx)
        && ei > si
    {
        let mut out: Vec<String> = Vec::with_capacity(lines.len());
        for l in &lines[..si] {
            out.push((*l).to_owned());
        }
        for bl in block.split('\n') {
            out.push(bl.to_owned());
        }
        for l in &lines[ei + 1..] {
            out.push((*l).to_owned());
        }
        return Some(out.join("\n"));
    }

    // No existing block: insert right after the top metadata bullet block, before first `---`.
    let mut insert_at: Option<usize> = None;
    for (idx, line) in lines.iter().enumerate().take(24) {
        let t = line.trim();
        if t == "---" {
            insert_at = Some(idx);
            break;
        }
    }
    let at = insert_at?;
    // Trim trailing blank lines immediately before `---` for clean spacing.
    let mut prefix_end = at;
    while prefix_end > 0 && lines[prefix_end - 1].trim().is_empty() {
        prefix_end -= 1;
    }

    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 5);
    for l in &lines[..prefix_end] {
        out.push((*l).to_owned());
    }
    for bl in block.split('\n') {
        out.push(bl.to_owned());
    }
    out.push(String::new());
    for l in &lines[at..] {
        out.push((*l).to_owned());
    }
    Some(out.join("\n"))
}

fn inspect_local_submodule(
    slug: &str,
    sub_dir: &Path,
    upstream_repo: Option<&str>,
    today: &str,
) -> Option<ResearchFacts> {
    let sha_out = Command::new("git")
        .args(["-C", &sub_dir.to_string_lossy(), "rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !sha_out.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&sha_out.stdout).trim().to_owned();
    let tag = Command::new("git")
        .args([
            "-C",
            &sub_dir.to_string_lossy(),
            "describe",
            "--tags",
            "--abbrev=0",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty());

    let url = upstream_repo
        .map(|r| format!("https://github.com/{r}"))
        .unwrap_or_else(|| format!("local:{slug}"));

    Some(ResearchFacts {
        slug: slug.to_owned(),
        upstream_url: url,
        upstream_repo: upstream_repo.map(str::to_owned),
        spdx_license: None,
        latest_release: tag,
        default_branch: None,
        latest_commit: Some(sha),
        stars: None,
        open_issues: None,
        archived: false,
        pushed_at: None,
        description: None,
        homepage: None,
        last_verified: today.to_owned(),
        method: "local-submodule".to_owned(),
        etag: None,
        release_etag: None,
    })
}

fn detect_transport() -> Transport {
    if let Ok(out) = Command::new("gh").args(["auth", "status"]).output()
        && out.status.success()
    {
        return Transport::GhCli;
    }
    let token = env::var("GITHUB_TOKEN")
        .or_else(|_| env::var("GH_TOKEN"))
        .ok()
        .filter(|s| !s.is_empty());
    Transport::Curl { token }
}

fn fetch_github_facts(
    transport: &Transport,
    slug: &str,
    repo: &str,
    prev: Option<&ResearchFacts>,
    today: &str,
) -> Result<(ResearchFacts, bool), String> {
    let repo_endpoint = format!("repos/{repo}");
    let prev_etag = prev.and_then(|p| p.etag.as_deref());
    let repo_resp = api_get(transport, &repo_endpoint, prev_etag);

    let (mut facts, was_304) = match repo_resp {
        ApiResult::NotModified => {
            let mut f = prev
                .cloned()
                .ok_or_else(|| "received 304 without cached entry".to_owned())?;
            f.last_verified = today.to_owned();
            f.slug = slug.to_owned();
            return Ok((f, true));
        }
        ApiResult::NotFound => return Err("HTTP 404 (not found or private)".to_owned()),
        ApiResult::Error(e) => return Err(e),
        ApiResult::Ok { body, etag } => {
            let val = JsonValue::parse(&body)?;
            let full_name = val
                .get_opt_str("full_name")
                .unwrap_or_else(|| repo.to_owned());
            let spdx = val
                .get("license")
                .and_then(|l| l.get_opt_str("spdx_id"))
                .filter(|s| !s.is_empty());
            let html_url = val
                .get_opt_str("html_url")
                .unwrap_or_else(|| format!("https://github.com/{full_name}"));
            let f = ResearchFacts {
                slug: slug.to_owned(),
                upstream_url: html_url,
                upstream_repo: Some(full_name),
                spdx_license: spdx,
                latest_release: prev.and_then(|p| p.latest_release.clone()),
                default_branch: val.get_opt_str("default_branch"),
                latest_commit: prev.and_then(|p| p.latest_commit.clone()),
                stars: val.get_u64("stargazers_count"),
                open_issues: val.get_u64("open_issues_count"),
                archived: val.get_bool("archived").unwrap_or(false),
                pushed_at: val.get_opt_str("pushed_at"),
                description: val.get_opt_str("description"),
                homepage: val.get_opt_str("homepage"),
                last_verified: today.to_owned(),
                method: "github-api".to_owned(),
                etag,
                release_etag: prev.and_then(|p| p.release_etag.clone()),
            };
            (f, false)
        }
    };

    // Fetch latest release tag (best-effort; ignore 404 when repo uses tags only).
    let rel_endpoint = format!("repos/{repo}/releases/latest");
    match api_get(transport, &rel_endpoint, facts.release_etag.as_deref()) {
        ApiResult::Ok { body, etag } => {
            if let Ok(val) = JsonValue::parse(&body) {
                facts.latest_release = val.get_opt_str("tag_name");
                facts.release_etag = etag;
            }
        }
        ApiResult::NotModified => {}
        ApiResult::NotFound => {
            let tag_endpoint = format!("repos/{repo}/tags?per_page=1");
            if let ApiResult::Ok { body, .. } = api_get(transport, &tag_endpoint, None)
                && let Ok(val) = JsonValue::parse(&body)
                && let JsonValue::Array(arr) = val
                && let Some(first) = arr.first()
            {
                facts.latest_release = first.get_opt_str("name");
            }
        }
        ApiResult::Error(_) => {}
    }

    Ok((facts, was_304))
}

fn api_get(transport: &Transport, endpoint: &str, etag: Option<&str>) -> ApiResult {
    match transport {
        Transport::GhCli => {
            let mut cmd = Command::new("gh");
            cmd.args(["api", "--include", endpoint]);
            if let Some(tag) = etag {
                cmd.args(["-H", &format!("If-None-Match: {tag}")]);
            }
            let Ok(out) = cmd.output() else {
                return ApiResult::Error("failed to invoke gh cli".to_owned());
            };
            let raw = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            if raw.contains("304 Not Modified") {
                return ApiResult::NotModified;
            }
            if !out.status.success() {
                if raw.contains("404 Not Found") || err.contains("404") {
                    return ApiResult::NotFound;
                }
                return ApiResult::Error(
                    err.trim()
                        .lines()
                        .next()
                        .unwrap_or("gh api failed")
                        .to_owned(),
                );
            }
            split_http_headers_body(&raw)
        }
        Transport::Curl { token } => {
            let url = format!("https://api.github.com/{endpoint}");
            let mut cmd = Command::new("curl");
            cmd.args([
                "-sS",
                "-L",
                "-i",
                "--max-time",
                "15",
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "User-Agent: sharbh-srx-dossier/0.0.1",
            ]);
            if let Some(tok) = token {
                cmd.args(["-H", &format!("Authorization: Bearer {tok}")]);
            }
            if let Some(tag) = etag {
                cmd.args(["-H", &format!("If-None-Match: {tag}")]);
            }
            cmd.arg(&url);
            let Ok(out) = cmd.output() else {
                return ApiResult::Error("failed to invoke curl".to_owned());
            };
            if !out.status.success() {
                return ApiResult::Error("curl failed".to_owned());
            }
            let raw = String::from_utf8_lossy(&out.stdout).to_string();
            split_http_headers_body(&raw)
        }
    }
}

fn split_http_headers_body(raw: &str) -> ApiResult {
    // Handle possible redirect blocks by taking the last HTTP header block before body.
    let sep = if raw.contains("\r\n\r\n") {
        "\r\n\r\n"
    } else {
        "\n\n"
    };
    let parts = raw.split(sep);
    let mut headers = "";
    let mut body_parts: Vec<&str> = Vec::new();
    for chunk in parts {
        if chunk.starts_with("HTTP/") {
            headers = chunk;
            body_parts.clear();
        } else {
            body_parts.push(chunk);
        }
    }
    let body = body_parts.join(sep);
    let status_line = headers.lines().next().unwrap_or("");
    if status_line.contains(" 304") {
        return ApiResult::NotModified;
    }
    if status_line.contains(" 404") {
        return ApiResult::NotFound;
    }
    if status_line.contains(" 403") || status_line.contains(" 429") {
        return ApiResult::Error(format!("rate limited or forbidden ({status_line})"));
    }
    if !status_line.is_empty() && !status_line.contains(" 200") && !status_line.contains(" 201") {
        return ApiResult::Error(format!("unexpected HTTP status: {status_line}"));
    }
    let etag = headers.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("etag:") {
            let offset = line.len() - rest.len();
            Some(line[offset..].trim().to_owned())
        } else {
            None
        }
    });
    ApiResult::Ok { body, etag }
}
