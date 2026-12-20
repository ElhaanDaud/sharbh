use crate::audit::collect_dossier_paths;
use crate::json::JsonValue;
use crate::model::{CACHE_REL_PATH, DossierCache, extract_github_repo};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct SourceEntry {
    pub id: String,
    pub kind: String, // "awesome" or "topic"
    pub raw: String,
}

#[derive(Debug, Clone)]
pub struct DiscoveredRepo {
    pub repo: String,
    pub stars: Option<u64>,
    pub license: Option<String>,
    pub description: Option<String>,
    pub source: String,
}

#[derive(Debug, Default, Clone)]
pub struct DiscoverReport {
    pub sources_parsed: usize,
    pub cataloged_repos: usize,
    pub alias_entries: usize,
    pub excluded_entries: usize,
    pub broken_links: Vec<String>,
    pub candidates: Vec<DiscoveredRepo>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct ParsedSources {
    pub sources: Vec<SourceEntry>,
    pub aliases: Vec<String>,
    pub exclusions: Vec<String>,
    pub broken_links: Vec<String>,
}

pub fn discover_repo(root: &Path, offline: bool, limit: usize) -> Result<DiscoverReport, String> {
    let sources_path = root.join("dossiers/sources.md");
    let sources_text = fs::read_to_string(&sources_path)
        .map_err(|e| format!("failed to read {}: {e}", sources_path.display()))?;

    let parsed = parse_sources_md(root, &sources_text)?;
    let sources = parsed.sources;
    let aliases = parsed.aliases;
    let exclusions = parsed.exclusions;
    let broken_links = parsed.broken_links;
    let cataloged = collect_cataloged_repos(root)?;

    let mut known: HashSet<String> = cataloged.clone();
    for a in &aliases {
        known.insert(a.to_ascii_lowercase());
    }
    for e in &exclusions {
        known.insert(e.to_ascii_lowercase());
    }

    let mut report = DiscoverReport {
        sources_parsed: sources.len(),
        cataloged_repos: cataloged.len(),
        alias_entries: aliases.len(),
        excluded_entries: exclusions.len(),
        broken_links,
        candidates: Vec::new(),
        warnings: Vec::new(),
    };

    if offline {
        return Ok(report);
    }

    let cache_path = root.join(CACHE_REL_PATH);
    let mut cache = DossierCache::load(&cache_path);
    let mut seen_new = HashSet::new();

    for src in sources {
        if limit > 0 && report.candidates.len() >= limit {
            break;
        }
        if src.kind == "topic" {
            let topic = src.id.trim_start_matches("topic:");
            let endpoint = format!("search/repositories?q=topic:{topic}&sort=updated&per_page=30");
            match fetch_gh_json(&endpoint) {
                Ok(val) => {
                    if let Some(items) = val.get_array("items") {
                        for item in items {
                            if let Some(full) = item.get_opt_str("full_name") {
                                let key = full.to_ascii_lowercase();
                                if !known.contains(&key) && seen_new.insert(key) {
                                    let lic =
                                        item.get("license").and_then(|l| l.get_opt_str("spdx_id"));
                                    report.candidates.push(DiscoveredRepo {
                                        repo: full,
                                        stars: item.get_u64("stargazers_count"),
                                        license: lic,
                                        description: item.get_opt_str("description"),
                                        source: src.id.clone(),
                                    });
                                }
                            }
                        }
                    }
                }
                Err(e) => report.warnings.push(format!("{}: {e}", src.id)),
            }
        } else {
            // Awesome list README via gh api raw accept header.
            let url = format!(
                "https://raw.githubusercontent.com/{}/HEAD/README.md",
                src.id
            );
            let etag = cache.discover_etags.get(&src.id).cloned();
            let mut cmd = Command::new("curl");
            cmd.args(["-sS", "-L", "--max-time", "15", "-f"]);
            if let Some(t) = etag.as_deref() {
                cmd.args(["-H", &format!("If-None-Match: {t}")]);
            }
            cmd.arg(&url);
            match cmd.output() {
                Ok(out) if out.status.success() => {
                    let body = String::from_utf8_lossy(&out.stdout);
                    for repo in extract_all_github_repos(&body) {
                        let key = repo.to_ascii_lowercase();
                        if !known.contains(&key)
                            && !key.eq_ignore_ascii_case(&src.id)
                            && seen_new.insert(key)
                        {
                            report.candidates.push(DiscoveredRepo {
                                repo,
                                stars: None,
                                license: None,
                                description: None,
                                source: src.id.clone(),
                            });
                            if limit > 0 && report.candidates.len() >= limit {
                                break;
                            }
                        }
                    }
                    cache.discover_etags.insert(src.id.clone(), String::new());
                }
                Ok(_) => report
                    .warnings
                    .push(format!("{}: failed to fetch README.md", src.id)),
                Err(e) => report.warnings.push(format!("{}: {e}", src.id)),
            }
        }
    }

    let _ = cache.save(&cache_path);
    Ok(report)
}

pub fn parse_sources_md(root: &Path, text: &str) -> Result<ParsedSources, String> {
    let mut sources = Vec::new();
    let mut aliases = Vec::new();
    let mut exclusions = Vec::new();
    let mut broken_links = Vec::new();

    #[derive(Copy, Clone, PartialEq, Eq)]
    enum Section {
        None,
        Matrix,
        Alias,
        Exclude,
    }

    let mut sec = Section::None;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(h2) = trimmed.strip_prefix("## ") {
            let lower = h2.to_ascii_lowercase();
            sec = if lower.contains("source coverage matrix") {
                Section::Matrix
            } else if lower.contains("alias") {
                Section::Alias
            } else if lower.contains("exclusion") {
                Section::Exclude
            } else {
                Section::None
            };
            continue;
        }
        if !trimmed.starts_with('|')
            || trimmed.starts_with("| :---")
            || trimmed.starts_with("| ---:")
        {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        match sec {
            Section::Matrix => {
                if let Some(cell) = cols.get(2) {
                    let clean = cell.replace('`', "");
                    let id = clean.split_whitespace().next().unwrap_or("");
                    if let Some(topic) = id.strip_prefix("topic:") {
                        sources.push(SourceEntry {
                            id: format!("topic:{topic}"),
                            kind: "topic".to_owned(),
                            raw: clean,
                        });
                    } else if id.contains('/') {
                        sources.push(SourceEntry {
                            id: id.to_owned(),
                            kind: "awesome".to_owned(),
                            raw: clean,
                        });
                    }
                }
            }
            Section::Alias => {
                if let Some(repo_cell) = cols.get(1) {
                    for part in repo_cell.split(',') {
                        let clean = part.replace('`', "").trim().to_owned();
                        if clean.contains('/') && !clean.contains("Harvested") {
                            aliases.push(clean);
                        }
                    }
                }
                if let Some(target_cell) = cols.get(2)
                    && let Some(link) = extract_relative_md_link(target_cell)
                {
                    let target = root.join("dossiers").join(&link);
                    if !target.is_file() {
                        broken_links.push(format!(
                            "dossiers/sources.md:{}: missing alias target {link}",
                            idx + 1
                        ));
                    }
                }
            }
            Section::Exclude => {
                if let Some(repo_cell) = cols.get(1) {
                    for part in repo_cell.split(',') {
                        let clean = part.replace('`', "").trim().to_owned();
                        if clean.contains('/') && !clean.contains("Repository") {
                            exclusions.push(clean);
                        }
                    }
                }
            }
            Section::None => {}
        }
    }

    Ok(ParsedSources {
        sources,
        aliases,
        exclusions,
        broken_links,
    })
}

fn collect_cataloged_repos(root: &Path) -> Result<HashSet<String>, String> {
    let mut set = HashSet::new();
    for path in collect_dossier_paths(&root.join("dossiers"))? {
        if let Ok(text) = fs::read_to_string(&path) {
            for repo in extract_all_github_repos(&text) {
                set.insert(repo.to_ascii_lowercase());
            }
        }
    }
    Ok(set)
}

fn extract_all_github_repos(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some(idx) = rest.find("github.com/") {
            let slice = &rest[idx..];
            if let Some(repo) = extract_github_repo(slice) {
                let lower = repo.to_ascii_lowercase();
                if seen.insert(lower) {
                    out.push(repo);
                }
            }
            rest = &slice["github.com/".len()..];
        }
        // Also pick up backticked `owner/repo` table entries in cluster dossiers.
        if line.trim_start().starts_with('|') {
            let mut r = line;
            while let Some(open) = r.find('`') {
                let after = &r[open + 1..];
                let Some(close) = after.find('`') else {
                    break;
                };
                let token = after[..close].trim();
                if let Some((owner, repo)) = token.split_once('/')
                    && !repo.contains('/')
                    && crate::model::is_valid_repo_pair(owner, repo)
                {
                    let pair = format!("{owner}/{repo}");
                    let lower = pair.to_ascii_lowercase();
                    if seen.insert(lower) {
                        out.push(pair);
                    }
                }
                r = &after[close + 1..];
            }
        }
    }
    out
}

fn extract_relative_md_link(cell: &str) -> Option<String> {
    let open = cell.find("](")?;
    let after = &cell[open + 2..];
    let close = after.find(')')?;
    let target = after[..close].trim();
    if target.starts_with("./") || target.starts_with("../") {
        Some(target.to_owned())
    } else {
        None
    }
}

fn fetch_gh_json(endpoint: &str) -> Result<JsonValue, String> {
    let out = Command::new("gh")
        .args(["api", endpoint])
        .output()
        .map_err(|e| format!("failed to run gh api: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    JsonValue::parse(&String::from_utf8_lossy(&out.stdout))
}
