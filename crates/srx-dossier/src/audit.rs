use crate::model::{
    BANNED_STE_TERMS, DepthBreakdown, DepthGrade, DossierAudit, REQUIRED_SURFACES, RESEARCH_END,
    RESEARCH_START, extract_header_upstream_repo, extract_meta_field, extract_verdict,
    is_tier1_slug, parse_gitmodules,
};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckViolation {
    pub file: String,
    pub line: usize,
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct AuditSummary {
    pub total: usize,
    pub deep: usize,
    pub moderate: usize,
    pub shallow: usize,
    pub stub: usize,
    pub avg_score: u32,
    pub with_urls: usize,
    pub with_upstream_repo: usize,
    pub with_research_block: usize,
    pub with_surface_table: usize,
    pub with_primary_sources: usize,
    pub with_mermaid: usize,
    pub with_release_notes: usize,
    pub with_settings_schema: usize,
    pub with_workflow_analysis: usize,
    pub build_grade: usize,
    pub tier1_count: usize,
    pub tier1_avg_score: u32,
    pub tier1_below_85: usize,
}

pub fn collect_dossier_paths(design_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    if !design_dir.is_dir() {
        return Ok(out);
    }
    let entries = fs::read_dir(design_dir)
        .map_err(|e| format!("failed to read {}: {e}", design_dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read dir entry: {e}"))?;
        let p = entry.path();
        if p.is_dir() {
            let readme = p.join("README.md");
            if readme.is_file() {
                out.push(readme);
            }
        }
    }
    out.sort();
    Ok(out)
}

pub fn audit_repo(root: &Path) -> Result<Vec<DossierAudit>, String> {
    let submodules = parse_gitmodules(&root.join(".gitmodules"));
    let paths = collect_dossier_paths(&root.join("design"))?;
    let mut audits = Vec::with_capacity(paths.len());
    for path in paths {
        let Some(slug) = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let rel = format!("design/{slug}/README.md");
        audits.push(audit_dossier_text(&slug, &rel, &text, &submodules));
    }
    Ok(audits)
}

pub fn summarize_audits(audits: &[DossierAudit]) -> AuditSummary {
    let mut s = AuditSummary {
        total: audits.len(),
        deep: 0,
        moderate: 0,
        shallow: 0,
        stub: 0,
        avg_score: 0,
        with_urls: 0,
        with_upstream_repo: 0,
        with_research_block: 0,
        with_surface_table: 0,
        with_primary_sources: 0,
        with_mermaid: 0,
        with_release_notes: 0,
        with_settings_schema: 0,
        with_workflow_analysis: 0,
        build_grade: 0,
        tier1_count: 0,
        tier1_avg_score: 0,
        tier1_below_85: 0,
    };
    let mut sum: u64 = 0;
    let mut t1_sum: u64 = 0;
    for a in audits {
        sum += a.score as u64;
        match a.grade {
            DepthGrade::Deep => s.deep += 1,
            DepthGrade::Moderate => s.moderate += 1,
            DepthGrade::Shallow => s.shallow += 1,
            DepthGrade::Stub => s.stub += 1,
        }
        if a.url_count > 0 {
            s.with_urls += 1;
        }
        if a.upstream_repo.is_some() {
            s.with_upstream_repo += 1;
        }
        if a.has_research_block {
            s.with_research_block += 1;
        }
        if a.has_surface_table {
            s.with_surface_table += 1;
        }
        if a.has_primary_sources_section {
            s.with_primary_sources += 1;
        }
        if a.has_mermaid {
            s.with_mermaid += 1;
        }
        if a.has_release_notes {
            s.with_release_notes += 1;
        }
        if a.has_settings_schema {
            s.with_settings_schema += 1;
        }
        if a.has_workflow_analysis {
            s.with_workflow_analysis += 1;
        }
        if a.is_build_grade() {
            s.build_grade += 1;
        }
        if a.is_tier1 {
            s.tier1_count += 1;
            t1_sum += a.score as u64;
            if a.score < 85 {
                s.tier1_below_85 += 1;
            }
        }
    }
    if !audits.is_empty() {
        s.avg_score = (sum / audits.len() as u64) as u32;
    }
    if s.tier1_count > 0 {
        s.tier1_avg_score = (t1_sum / s.tier1_count as u64) as u32;
    }
    s
}

pub fn audit_dossier_text(
    slug: &str,
    rel_path: &str,
    text: &str,
    submodules: &BTreeMap<String, String>,
) -> DossierAudit {
    let lines: Vec<&str> = text.lines().collect();
    let title = lines
        .iter()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
        .unwrap_or(slug)
        .to_owned();
    let verdict = extract_verdict(text).unwrap_or("Unknown").to_owned();
    let license = extract_meta_field(&lines, &["Access & License", "Access and License"])
        .unwrap_or_else(|| "Unknown".to_owned());
    let track =
        extract_meta_field(&lines, &["Category"]).unwrap_or_else(|| "Uncategorized".to_owned());
    let is_cluster = extract_meta_field(&lines, &["Cluster Scope"]).is_some()
        || title.to_ascii_lowercase().contains("cluster");
    let is_tier1 = is_tier1_slug(slug);
    let upstream_repo = submodules
        .get(slug)
        .cloned()
        .or_else(|| extract_header_upstream_repo(&lines));

    let mut issues = Vec::new();

    // 1. Primary sources (15 pts)
    let urls = collect_external_urls(text);
    let has_primary_sources_section = has_h2_containing(&lines, "primary source");
    let primary_sources = if urls.len() >= 3 && has_primary_sources_section {
        15
    } else if urls.len() >= 2 {
        12
    } else if urls.len() == 1 {
        8
    } else {
        issues.push("missing external primary source URLs".to_owned());
        0
    };

    // 2. Verified facts block (15 pts)
    let (has_research_block, research_block_valid, research_content) = check_research_block(&lines);
    let has_release_or_commit = contains_any_lower(
        &research_content,
        &[
            "release `",
            "commit `",
            "version `",
            "snapshot",
            "verified `",
        ],
    ) || contains_any_lower(
        &lines.iter().take(24).copied().collect::<Vec<_>>().join(" "),
        &["commit `", "version `", "v1.", "v2.", "v0.", "verified"],
    );
    let has_known_license = !license.eq_ignore_ascii_case("unknown")
        && !license.to_ascii_lowercase().contains("unverified");
    let verified_facts = if has_research_block && research_block_valid {
        10 + if has_release_or_commit && has_known_license {
            5
        } else if has_release_or_commit || has_known_license {
            3
        } else {
            0
        }
    } else {
        if has_research_block && !research_block_valid {
            issues.push("malformed srx:research marker pair".to_owned());
        } else {
            issues.push("missing srx:research verified snapshot block".to_owned());
        }
        if has_release_or_commit && has_known_license {
            4
        } else if has_known_license {
            2
        } else {
            0
        }
    };

    // 3. Surface audit (15 pts)
    let (surface_hits, has_surface_table) = count_surface_table_rows(&lines);
    let has_hidden_flags = has_h3_containing(&lines, "hidden")
        || has_h3_containing(&lines, "unofficial")
        || has_h3_containing(&lines, "environment variable")
        || has_h3_containing(&lines, "flag")
        || has_h3_containing(&lines, "wrapper");
    let surface_audit = if has_surface_table && surface_hits == REQUIRED_SURFACES.len() {
        12 + if has_hidden_flags { 3 } else { 0 }
    } else if has_surface_table && surface_hits >= 4 {
        issues.push(format!(
            "surface audit table covers {surface_hits}/8 required surfaces"
        ));
        6 + if has_hidden_flags { 2 } else { 0 }
    } else if has_h3_containing(&lines, "surfaces") {
        issues.push("missing 8-row Surface Audit table".to_owned());
        4
    } else {
        issues.push("missing Surface Audit section".to_owned());
        0
    };

    // 4. Technical depth (20 pts)
    let core_text = extract_h2_body(
        &lines,
        &["core concept", "core capabilit", "source-verified"],
    );
    let core_bullets = core_text
        .iter()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with("* ") || t.starts_with("- ") || t.starts_with('|')
        })
        .count();
    let backtick_tokens = count_backtick_tokens(&core_text.join("\n"));
    let depth_threshold = if is_cluster { 85 } else { 110 };
    let line_pts: u32 = if lines.len() >= depth_threshold {
        6
    } else if lines.len() >= 80 {
        4
    } else if lines.len() >= 60 {
        2
    } else {
        0
    };
    let bullet_pts: u32 = if core_bullets >= 10 {
        7
    } else if core_bullets >= 6 {
        5
    } else if core_bullets >= 3 {
        3
    } else {
        1
    };
    let token_pts: u32 = if backtick_tokens >= 18 {
        7
    } else if backtick_tokens >= 10 {
        5
    } else if backtick_tokens >= 5 {
        3
    } else {
        0
    };
    let technical_depth = line_pts + bullet_pts + token_pts;
    if technical_depth < 14 {
        issues.push(format!(
            "thin technical depth ({}/20; {} lines, {} core items, {} code tokens)",
            technical_depth,
            lines.len(),
            core_bullets,
            backtick_tokens
        ));
    }

    // 5. Empirical metrics (10 pts)
    let has_metrics_section =
        has_h2_containing(&lines, "empirical metric") || has_h2_containing(&lines, "benchmark");
    let lower_all = text.to_ascii_lowercase();
    let metric_hits = count_metric_indicators(&lower_all);
    let empirical_metrics =
        if has_metrics_section && (metric_hits >= 2 || lower_all.contains("unmeasured")) {
            10
        } else if has_metrics_section {
            7
        } else if metric_hits >= 2 {
            5
        } else if metric_hits == 1 {
            3
        } else {
            issues.push("missing empirical metrics or Unmeasured disclosure".to_owned());
            0
        };

    // 6. Security posture, CVEs, and user pain points (10 pts)
    let has_security_section = has_h2_containing(&lines, "security posture")
        || has_h2_containing(&lines, "cve")
        || contains_any_lower(
            &lower_all,
            &["cve-", "ghsa-", "advisory", "sandbox", "trust boundar"],
        );
    let has_pains = has_h2_containing(&lines, "trade-off")
        || has_h2_containing(&lines, "limitation")
        || contains_any_lower(&lower_all, &["pain point", "issue #", "github issue"]);
    let has_explicit_security_h2 =
        has_h2_containing(&lines, "security posture") || has_h2_containing(&lines, "security");
    let sec_pts = if has_explicit_security_h2 {
        5
    } else if has_security_section {
        3
    } else {
        0
    };
    let pain_pts = if has_pains
        && contains_any_lower(
            &lower_all,
            &["pain point", "cve-", "issue #", "ghsa-", "disclosed"],
        ) {
        5
    } else if has_pains {
        3
    } else {
        0
    };
    let security_and_pains = sec_pts + pain_pts;
    if security_and_pains < 7 {
        issues.push("missing dedicated security/CVE or user pain-point audit".to_owned());
    }

    // 7. Sharbh mapping (10 pts)
    let has_how_h2 = has_h2_containing(&lines, "how sharbh surpasses");
    let has_sub_1 = has_h3_containing(&lines, "what makes");
    let has_sub_2 = has_h3_containing(&lines, "how sharbh outperforms");
    let has_sub_3 = has_h3_containing(&lines, "structural weakness");
    let has_crate_refs = contains_any_lower(
        &lower_all,
        &[
            "srxd",
            "srx-pty",
            "srx-ui",
            "srx-editor",
            "srx-vcs",
            "srx-sandbox",
            "srx-policy",
            "srx-agent",
            "srx-llm",
            "srx-index",
            "srx-verify",
            "srx-oracle",
            "srx-collab",
            "srx-relay",
        ],
    );
    let has_adr_or_ff = text.contains("ADR-000") || text.contains("FF-");
    let bad_core_license = has_bad_core_license(&lines);
    let sharbh_mapping = if bad_core_license {
        issues.push("core Sharbh license listed as MIT OR Apache-2.0 (must be MIT)".to_owned());
        0
    } else if has_how_h2 && has_sub_1 && has_sub_2 && has_sub_3 {
        6 + if has_crate_refs { 2 } else { 0 } + if has_adr_or_ff { 2 } else { 0 }
    } else if has_how_h2 {
        issues.push("missing one of the three mandatory Sharbh subsections".to_owned());
        4
    } else {
        issues.push("missing ## How Sharbh Surpasses or Uses This".to_owned());
        0
    };

    // 8. Visual Mermaid & STE-100 hygiene (5 pts)
    let (has_mermaid, mermaid_valid) = check_mermaid_blocks(&lines);
    let banned_hits = find_banned_ste_terms(&lines);
    let visual_pts = if is_cluster {
        if has_truncated_cluster_cell(&lines) {
            issues.push("cluster table contains truncated '...' cell".to_owned());
            0
        } else {
            3
        }
    } else if has_mermaid && mermaid_valid {
        3
    } else if has_mermaid && !mermaid_valid {
        issues.push("mermaid diagram contains invalid HTML or angle brackets".to_owned());
        1
    } else {
        if is_tier1 {
            issues.push("missing mermaid architecture diagram".to_owned());
        }
        0
    };
    let ste_pts = if banned_hits.is_empty() {
        2
    } else {
        issues.push(format!(
            "banned STE-100 term(s): {}",
            banned_hits.join(", ")
        ));
        0
    };
    let visual_and_ste100 = visual_pts + ste_pts;

    let breakdown = DepthBreakdown {
        primary_sources,
        verified_facts,
        surface_audit,
        technical_depth,
        empirical_metrics,
        security_and_pains,
        sharbh_mapping,
        visual_and_ste100,
    };
    let score = breakdown.total();
    let grade = DepthGrade::from_score(score);

    let has_release_notes = has_h2_containing(&lines, "release note")
        || has_h2_containing(&lines, "changelog")
        || has_h2_containing(&lines, "feature evolution");
    let has_settings_schema = has_h2_containing(&lines, "setting")
        || has_h2_containing(&lines, "configuration schema")
        || has_h2_containing(&lines, "keybinding");
    let has_workflow_analysis = has_h2_containing(&lines, "workflow analysis")
        || has_h2_containing(&lines, "developer workflow");

    DossierAudit {
        slug: slug.to_owned(),
        path: rel_path.to_owned(),
        title,
        verdict,
        license,
        track,
        lines: lines.len(),
        is_cluster,
        is_tier1,
        has_research_block,
        has_surface_table,
        has_primary_sources_section,
        has_mermaid,
        has_release_notes,
        has_settings_schema,
        has_workflow_analysis,
        url_count: urls.len(),
        upstream_repo,
        breakdown,
        score,
        grade,
        issues,
    }
}

pub fn check_dossiers(
    root: &Path,
    min_tier1_score: Option<u32>,
) -> Result<Vec<CheckViolation>, String> {
    let submodules = parse_gitmodules(&root.join(".gitmodules"));
    let paths = collect_dossier_paths(&root.join("design"))?;
    let mut violations = Vec::new();

    for path in paths {
        let Some(slug) = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        let rel = format!("design/{slug}/README.md");
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let lines: Vec<&str> = text.lines().collect();

        // 1. Canonical verdict.
        if extract_verdict(&text).is_none() {
            violations.push(CheckViolation {
                file: rel.clone(),
                line: 1,
                code: "DOSSIER_VERDICT",
                message:
                    "Missing canonical verdict (Supersede, Foundation, Interop, or Disqualified)."
                        .to_owned(),
            });
        }

        // 2. Research marker pair integrity.
        let start_count = lines.iter().filter(|l| l.trim() == RESEARCH_START).count();
        let end_count = lines.iter().filter(|l| l.trim() == RESEARCH_END).count();
        if start_count != end_count || start_count > 1 {
            violations.push(CheckViolation {
                file: rel.clone(),
                line: 1,
                code: "RESEARCH_MARKER",
                message: format!(
                    "Malformed srx:research marker pair (start={start_count}, end={end_count})."
                ),
            });
        } else if start_count == 1 {
            let s_idx = lines.iter().position(|l| l.trim() == RESEARCH_START);
            let e_idx = lines.iter().position(|l| l.trim() == RESEARCH_END);
            if let (Some(si), Some(ei)) = (s_idx, e_idx)
                && ei <= si
            {
                violations.push(CheckViolation {
                    file: rel.clone(),
                    line: si + 1,
                    code: "RESEARCH_MARKER",
                    message: "srx:research:end appears before srx:research:start.".to_owned(),
                });
            }
        }

        // 3. Do not claim Sharbh core license is MIT OR Apache-2.0.
        for (idx, line) in lines.iter().enumerate() {
            if is_bad_core_license_line(line) {
                violations.push(CheckViolation {
                    file: rel.clone(),
                    line: idx + 1,
                    code: "CORE_LICENSE",
                    message: "Sharbh core license is `MIT`, not `MIT OR Apache-2.0`.".to_owned(),
                });
            }
        }

        // 4. Optional Tier-1 minimum score gate.
        if let Some(min_score) = min_tier1_score {
            let audit = audit_dossier_text(&slug, &rel, &text, &submodules);
            if audit.is_tier1 && audit.score < min_score {
                violations.push(CheckViolation {
                    file: rel,
                    line: 1,
                    code: "TIER1_DEPTH",
                    message: format!(
                        "Tier-1 score {} is below required minimum {min_score} ({}).",
                        audit.score,
                        audit.issues.join("; ")
                    ),
                });
            }
        }
    }

    Ok(violations)
}

fn check_research_block(lines: &[&str]) -> (bool, bool, String) {
    let mut start: Option<usize> = None;
    let mut end: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t == RESEARCH_START {
            if start.is_some() {
                return (true, false, String::new());
            }
            start = Some(i);
        } else if t == RESEARCH_END {
            if end.is_some() {
                return (true, false, String::new());
            }
            end = Some(i);
        }
    }
    match (start, end) {
        (Some(s), Some(e)) if e > s => (true, true, lines[s + 1..e].join("\n")),
        (None, None) => (false, false, String::new()),
        _ => (true, false, String::new()),
    }
}

fn collect_external_urls(text: &str) -> HashSet<String> {
    let mut urls = HashSet::new();
    for scheme in ["https://", "http://"] {
        let mut rest = text;
        while let Some(idx) = rest.find(scheme) {
            let after = &rest[idx..];
            let url: String = after
                .chars()
                .take_while(|c| {
                    !c.is_whitespace() && !matches!(c, ')' | ']' | '>' | '"' | '\'' | '`')
                })
                .collect();
            let cleaned = url.trim_end_matches(['.', ',', ';', ':']);
            if cleaned.len() > scheme.len() + 3 {
                urls.insert(cleaned.to_owned());
            }
            rest = &after[scheme.len()..];
        }
    }
    urls
}

fn has_h2_containing(lines: &[&str], needle: &str) -> bool {
    let mut in_fence = false;
    for line in lines {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence
            && let Some(h2) = line.trim().strip_prefix("## ")
            && h2.to_ascii_lowercase().contains(needle)
        {
            return true;
        }
    }
    false
}

fn has_h3_containing(lines: &[&str], needle: &str) -> bool {
    let mut in_fence = false;
    for line in lines {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence
            && let Some(h3) = line.trim().strip_prefix("### ")
            && h3.to_ascii_lowercase().contains(needle)
        {
            return true;
        }
    }
    false
}

fn extract_h2_body<'a>(lines: &'a [&'a str], needles: &[&str]) -> Vec<&'a str> {
    let mut active = false;
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in lines {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence && let Some(h2) = line.trim().strip_prefix("## ") {
            let lower = h2.to_ascii_lowercase();
            active = needles.iter().any(|n| lower.contains(n));
            continue;
        }
        if active {
            out.push(*line);
        }
    }
    out
}

fn count_surface_table_rows(lines: &[&str]) -> (usize, bool) {
    let section = extract_h2_body(lines, &["surface audit"]);
    if section.is_empty() {
        return (0, false);
    }
    let mut found = HashSet::new();
    let mut saw_table = false;
    for line in section {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        saw_table = true;
        let first_cell = trimmed
            .split('|')
            .nth(1)
            .unwrap_or("")
            .replace(['*', '`'], "");
        let cell_clean = first_cell.trim();
        for surface in REQUIRED_SURFACES {
            if cell_clean.eq_ignore_ascii_case(surface) {
                found.insert(*surface);
            }
        }
    }
    (found.len(), saw_table)
}

fn count_backtick_tokens(text: &str) -> usize {
    let mut count = 0usize;
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        if close >= 2 {
            count += 1;
        }
        rest = &after[close + 1..];
    }
    count
}

fn count_metric_indicators(lower: &str) -> usize {
    const TOKENS: &[&str] = &[
        "mib",
        " mb",
        " gb",
        " kb",
        " ms",
        "fps",
        "rss",
        "latency",
        "throughput",
        "tokens/s",
        "benchmark",
        "cold start",
        "binary size",
        "overhead",
        "stars",
        "swe-bench",
        "memory",
    ];
    TOKENS.iter().filter(|t| lower.contains(**t)).count()
}

fn contains_any_lower(text: &str, needles: &[&str]) -> bool {
    let lower = text.to_ascii_lowercase();
    needles.iter().any(|n| lower.contains(n))
}

fn is_bad_core_license_line(line: &str) -> bool {
    if !line.contains("MIT OR Apache-2.0") {
        return false;
    }
    let lower = line.to_ascii_lowercase();
    if lower.contains("allowlist")
        || lower.contains("dual-licensed")
        || lower.contains("dual `mit or apache-2.0`")
        || lower.contains("`sqlx` (`mit or apache-2.0`)")
    {
        return false;
    }
    lower.contains("sharbh's")
        || lower.contains("sharbh core")
        || lower.contains("sharbh remains")
        || lower.contains("clean-room implements")
        || lower.contains("inside an open")
}

fn has_bad_core_license(lines: &[&str]) -> bool {
    lines.iter().any(|line| is_bad_core_license_line(line))
}

fn check_mermaid_blocks(lines: &[&str]) -> (bool, bool) {
    let mut in_mermaid = false;
    let mut found = false;
    let mut valid = true;
    for line in lines {
        let trimmed = line.trim();
        if !in_mermaid && trimmed.starts_with("```mermaid") {
            in_mermaid = true;
            found = true;
            continue;
        }
        if in_mermaid && trimmed.starts_with("```") {
            in_mermaid = false;
            continue;
        }
        if in_mermaid {
            if trimmed.contains("<br") || trimmed.contains("<div") || trimmed.contains("<span") {
                valid = false;
            }
            // Disallow bare angle brackets inside quoted node labels.
            if let Some(q1) = trimmed.find('"')
                && let Some(q2_rel) = trimmed[q1 + 1..].find('"')
            {
                let label = &trimmed[q1 + 1..q1 + 1 + q2_rel];
                if label.contains('<') || label.contains('>') {
                    valid = false;
                }
            }
        }
    }
    if in_mermaid {
        valid = false;
    }
    (found, valid)
}

fn find_banned_ste_terms(lines: &[&str]) -> Vec<String> {
    let mut hits = Vec::new();
    let mut in_fence = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || trimmed.starts_with("<!--") {
            continue;
        }
        let cleaned = strip_code_and_urls(trimmed).to_ascii_lowercase();
        for term in BANNED_STE_TERMS {
            if contains_word_phrase(&cleaned, term) && !hits.iter().any(|h| h == term) {
                hits.push((*term).to_owned());
            }
        }
    }
    hits
}

fn strip_code_and_urls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            out.push(' ');
            continue;
        }
        if !in_code {
            out.push(ch);
        }
    }
    out.split_whitespace()
        .filter(|tok| !tok.contains("http://") && !tok.contains("https://"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn contains_word_phrase(haystack: &str, phrase: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = haystack[start..].find(phrase) {
        let idx = start + rel;
        let end = idx + phrase.len();
        let before_ok = idx == 0
            || !haystack[..idx]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        start = idx + phrase.len();
    }
    false
}

fn has_truncated_cluster_cell(lines: &[&str]) -> bool {
    lines.iter().any(|line| {
        let t = line.trim();
        t.starts_with('|') && (t.contains("...|") || t.contains("... |") || t.contains("..."))
    })
}
