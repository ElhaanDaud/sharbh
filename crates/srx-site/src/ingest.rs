use crate::error::SiteError;
use crate::{MAX_SITE_TEXT_FILE_BYTES, read_regular_bytes_capped, read_regular_utf8_capped};
use srx_docgen::scan::{RepoFacts, scan_repo};
use srx_research::model::Catalog;
use srx_research::sha256::sha256_hex;
use srx_track::json::JsonValue;
use srx_track::model::{LEDGER_REL_PATH, Ledger};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const SUBTRACK_DEFS: &[(&str, &str)] = &[
    ("1", "1. Terminals & Mux"),
    ("2", "2. Orchestrators & Worktrees"),
    ("3", "3. Code Editors & IDEs"),
    ("4", "4. CLI Coding Agents"),
    ("5", "5. Cloud Workspaces & Sandboxes"),
    ("6", "6. Security, Policy & Review"),
    ("7", "7. Skills, Specs & Planning"),
    ("8a", "8A. Local LLM Engines"),
    ("8b", "8B. Rust Agent SDKs"),
    ("8c", "8C. Memory, QA & Eval"),
    ("8d", "8D. AI-Native Languages"),
    ("9", "9. Observability & Gateways"),
    ("10", "10. Database & Data Agents"),
    ("11", "11. Design, Frontend & Mobile"),
    ("12", "12. CI/CD & Release Tooling"),
    ("13", "13. Voice & Accessibility"),
    ("14", "14. Formal Verification & Analysis"),
    ("15", "15. Fine-Tuning & Routing"),
    ("16a", "16A. Collab, VCS & Protocols"),
    ("16b", "16B. CNCF & Cloud-Native"),
];

#[derive(Debug, Clone)]
pub struct ToolRow {
    pub slug: String,
    pub name: String,
    pub verdict: String,
    pub verdict_code: &'static str,
    pub subtrack_id: &'static str,
    pub subtrack_label: &'static str,
    pub license: String,
    pub dossier_path: String,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct DocPage {
    pub slug: String,
    pub title: String,
    pub rel_path: String,
    pub source_dir: String,
    pub summary: String,
    pub body_md: String,
}

#[derive(Debug, Clone)]
pub struct GameRound {
    pub id: String,
    pub prompt: String,
    pub choices: Vec<String>,
    pub answer_index: usize,
    pub explanation: String,
}

#[derive(Debug, Clone)]
pub struct GameScenario {
    pub game: String,
    pub title: String,
    pub subtitle: String,
    pub personas: Vec<String>,
    pub spec_ref: String,
    pub rounds: Vec<GameRound>,
}

#[derive(Debug, Clone)]
pub struct ReleaseArtifact {
    pub os: String,
    pub arch: String,
    pub filename: String,
    pub bytes: u64,
    pub sha256: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct ReleaseManifest {
    pub version: String,
    pub tag: String,
    pub published_at: String,
    pub artifacts: Vec<ReleaseArtifact>,
    pub manifest_sha256: String,
}

#[derive(Debug, Clone)]
pub struct SiteData {
    pub repo_root: PathBuf,
    pub facts: RepoFacts,
    pub ledger: Ledger,
    pub catalog: Catalog,
    pub tools: Vec<ToolRow>,
    pub scenarios: Vec<GameScenario>,
    pub specs_docs: Vec<DocPage>,
    pub adr_docs: Vec<DocPage>,
    pub feature_docs: Vec<DocPage>,
    pub research_briefs: Vec<DocPage>,
    pub guide_docs: Vec<DocPage>,
    pub learn_handbooks: BTreeMap<String, DocPage>,
    pub changelog_md: String,
    pub matrix_md: String,
    pub roadmap_md: String,
    pub readme_md: String,
    pub workspace_crate_count: usize,
    pub release_manifest: Option<ReleaseManifest>,
}

fn is_safe_slug(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.contains("..")
        && !slug.contains('/')
        && !slug.contains('\\')
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn count_workspace_members(root: &Path) -> usize {
    let Ok(toml) = read_regular_utf8_capped(&root.join("Cargo.toml"), MAX_SITE_TEXT_FILE_BYTES)
    else {
        return 0;
    };
    let mut in_members = false;
    let mut count = 0usize;
    for raw in toml.lines() {
        let line = raw.trim();
        if line.starts_with("members = [") {
            in_members = true;
            if line.ends_with(']') {
                in_members = false;
            }
            continue;
        }
        if in_members {
            if line.starts_with(']') {
                break;
            }
            if line.starts_with('"') {
                count += 1;
            }
        }
    }
    count
}

pub fn normalize_verdict(raw: &str) -> (&'static str, &'static str) {
    match raw.trim() {
        "Supersede" => ("sup", "Supersede"),
        "Foundation" => ("fnd", "Foundation"),
        "Interop" => ("int", "Interop"),
        "Disqualified" => ("dis", "Disqualified"),
        _ => ("dis", "Disqualified"),
    }
}

pub fn normalize_subtrack(raw: &str) -> (&'static str, &'static str) {
    let upper = raw.trim().to_ascii_uppercase();
    // Explicit sub-track checks first to avoid matching "8" or "16" prematurely.
    if upper.contains("TRACK 8B") || upper.contains("SECTION 8B") {
        return SUBTRACK_DEFS[8];
    }
    if upper.contains("TRACK 8C") || upper.contains("SECTION 8C") {
        return SUBTRACK_DEFS[9];
    }
    if upper.contains("TRACK 8D") || upper.contains("SECTION 8D") {
        return SUBTRACK_DEFS[10];
    }
    if upper.contains("TRACK 8A") || upper.contains("SECTION 8A") {
        return SUBTRACK_DEFS[7];
    }
    if upper.contains("SECTION 16B") || upper.contains("TRACK 16B") {
        return SUBTRACK_DEFS[19];
    }
    if upper.contains("SECTION 16A") || upper.contains("TRACK 16A") || upper.contains("(TRACK 16A)")
    {
        return SUBTRACK_DEFS[18];
    }

    let after_prefix = upper
        .strip_prefix("SECTION ")
        .or_else(|| upper.strip_prefix("TRACK "))
        .unwrap_or(&upper);
    let num_str: String = after_prefix
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    match num_str.as_str() {
        "1" => SUBTRACK_DEFS[0],
        "2" => SUBTRACK_DEFS[1],
        "3" => SUBTRACK_DEFS[2],
        "4" => SUBTRACK_DEFS[3],
        "5" => SUBTRACK_DEFS[4],
        "6" => SUBTRACK_DEFS[5],
        "7" => SUBTRACK_DEFS[6],
        "8" => SUBTRACK_DEFS[7],
        "9" => SUBTRACK_DEFS[11],
        "10" => SUBTRACK_DEFS[12],
        "11" => SUBTRACK_DEFS[13],
        "12" => SUBTRACK_DEFS[14],
        "13" => SUBTRACK_DEFS[15],
        "14" => SUBTRACK_DEFS[16],
        "15" => SUBTRACK_DEFS[17],
        "16" => SUBTRACK_DEFS[18],
        _ => SUBTRACK_DEFS[18],
    }
}

pub fn ingest_repo(
    root: &Path,
    release_manifest_path: Option<&Path>,
) -> Result<SiteData, SiteError> {
    let facts = scan_repo(root)?;
    let ledger =
        Ledger::load_from_path(&root.join(LEDGER_REL_PATH)).map_err(SiteError::ParityMismatch)?;

    // Enforce strict dossier <-> ledger parity.
    if facts.dossiers.total != ledger.sources.len() {
        return Err(SiteError::ParityMismatch(format!(
            "srx-docgen found {} dossiers, but features/ledger.yaml has {} sources.",
            facts.dossiers.total,
            ledger.sources.len()
        )));
    }
    let mut sup = 0usize;
    let mut fnd = 0usize;
    let mut int = 0usize;
    let mut dis = 0usize;
    for src in &ledger.sources {
        if !is_safe_slug(&src.slug) {
            return Err(SiteError::InvalidManifest(format!(
                "Invalid unsafe ledger source slug '{}'.",
                src.slug
            )));
        }
        match src.verdict.as_str() {
            "Supersede" => sup += 1,
            "Foundation" => fnd += 1,
            "Interop" => int += 1,
            "Disqualified" => dis += 1,
            other => {
                return Err(SiteError::ParityMismatch(format!(
                    "Unknown ledger verdict '{other}' for source '{}'.",
                    src.slug
                )));
            }
        }
    }
    if sup != facts.dossiers.supersede
        || fnd != facts.dossiers.foundation
        || int != facts.dossiers.interop
        || dis != facts.dossiers.disqualified
    {
        return Err(SiteError::ParityMismatch(format!(
            "Verdict totals diverge: docgen=({}/{}/{}/{}), ledger=({sup}/{fnd}/{int}/{dis}).",
            facts.dossiers.supersede,
            facts.dossiers.foundation,
            facts.dossiers.interop,
            facts.dossiers.disqualified
        )));
    }

    let catalog = Catalog::load(&root.join(srx_research::CATALOG_REL_PATH))
        .map_err(SiteError::InvalidManifest)?;

    let mut summary_map: BTreeMap<String, String> = BTreeMap::new();
    for item in &ledger.items {
        summary_map
            .entry(item.source_slug.clone())
            .or_insert_with(|| truncate_chars(&item.title, 72));
    }

    let mut tools: Vec<ToolRow> = ledger
        .sources
        .iter()
        .map(|s| {
            let (verdict_code, verdict_label) = normalize_verdict(&s.verdict);
            let (subtrack_id, subtrack_label) = normalize_subtrack(&s.track);
            let summary = summary_map.get(&s.slug).cloned().unwrap_or_default();
            ToolRow {
                slug: s.slug.clone(),
                name: s.name.clone(),
                verdict: verdict_label.to_owned(),
                verdict_code,
                subtrack_id,
                subtrack_label,
                license: clean_inline_md(&s.license),
                dossier_path: s.dossier_path.clone(),
                summary,
            }
        })
        .collect();
    tools.sort_by(|a, b| a.slug.cmp(&b.slug));

    let scenarios = load_scenarios(root)?;
    let specs_docs = scan_dir_md_docs(root, "specs", true, false)?;
    let adr_docs = scan_dir_md_docs(root, "adr", false, true)?;
    let feature_docs = scan_dir_md_docs(root, "features", true, false)?;
    let research_briefs = scan_dir_md_docs(root, "research", true, false)?;
    let guide_docs = load_guide_docs(root)?;
    let learn_handbooks = load_learn_handbooks(root)?;

    let changelog_path = root.join("CHANGELOG.md");
    let changelog_md = if changelog_path.is_file() {
        read_regular_utf8_capped(&changelog_path, MAX_SITE_TEXT_FILE_BYTES)?
    } else {
        String::new()
    };
    let matrix_md =
        read_regular_utf8_capped(&root.join("features/matrix.md"), MAX_SITE_TEXT_FILE_BYTES)?;
    let roadmap_md =
        read_regular_utf8_capped(&root.join("design/roadmap.md"), MAX_SITE_TEXT_FILE_BYTES)?;
    let readme_md = read_regular_utf8_capped(&root.join("README.md"), MAX_SITE_TEXT_FILE_BYTES)?;
    let workspace_crate_count = count_workspace_members(root);

    let release_manifest = match release_manifest_path {
        Some(path) => Some(load_release_manifest(path)?),
        None => None,
    };

    Ok(SiteData {
        repo_root: root.to_path_buf(),
        facts,
        ledger,
        catalog,
        tools,
        scenarios,
        specs_docs,
        adr_docs,
        feature_docs,
        research_briefs,
        guide_docs,
        learn_handbooks,
        changelog_md,
        matrix_md,
        roadmap_md,
        readme_md,
        workspace_crate_count,
        release_manifest,
    })
}

fn load_scenarios(root: &Path) -> Result<Vec<GameScenario>, SiteError> {
    let mut out = Vec::new();
    for slug in ["cedar", "tokens", "lattice", "undo"] {
        let rel = format!("crates/srx-site/scenarios/{slug}.json");
        let path = root.join(&rel);
        if !path.is_file() {
            continue;
        }
        let text = read_regular_utf8_capped(&path, MAX_SITE_TEXT_FILE_BYTES)?;
        out.push(parse_scenario(&rel, &text)?);
    }
    Ok(out)
}

pub fn parse_scenario(rel: &str, text: &str) -> Result<GameScenario, SiteError> {
    let val = JsonValue::parse(text)
        .map_err(|e| SiteError::InvalidManifest(format!("{rel}: JSON parse error: {e}")))?;
    let schema_version = val.get_u64("schema_version").unwrap_or(0);
    if schema_version != 1 {
        return Err(SiteError::InvalidManifest(format!(
            "{rel}: unsupported schema_version {schema_version} (expected 1)."
        )));
    }
    let kind = val.get_str("kind").unwrap_or("");
    if kind != "single_choice" {
        return Err(SiteError::InvalidManifest(format!(
            "{rel}: unsupported kind '{kind}' (expected 'single_choice')."
        )));
    }
    let game = req_string(&val, "game", rel)?;
    if !is_safe_slug(&game) {
        return Err(SiteError::InvalidManifest(format!(
            "{rel}: invalid unsafe game slug '{game}'."
        )));
    }
    let title = req_string(&val, "title", rel)?;
    let subtitle = req_string(&val, "subtitle", rel)?;
    let spec_ref = req_string(&val, "spec_ref", rel)?;
    let personas = get_string_vec(&val, "personas");
    let raw_rounds = val.get_array("rounds").unwrap_or(&[]);
    let mut rounds = Vec::with_capacity(raw_rounds.len());
    for (idx, r) in raw_rounds.iter().enumerate() {
        let id = req_string(r, "id", rel)?;
        let prompt = req_string(r, "prompt", rel)?;
        let choices = get_string_vec(r, "choices");
        let answer_index = r.get_u64("answer_index").ok_or_else(|| {
            SiteError::InvalidManifest(format!("{rel}: round {idx} missing answer_index."))
        })? as usize;
        if answer_index >= choices.len() {
            return Err(SiteError::InvalidManifest(format!(
                "{rel}: round '{id}' answer_index {answer_index} out of range ({} choices).",
                choices.len()
            )));
        }
        let explanation = req_string(r, "explanation", rel)?;
        rounds.push(GameRound {
            id,
            prompt,
            choices,
            answer_index,
            explanation,
        });
    }
    Ok(GameScenario {
        game,
        title,
        subtitle,
        personas,
        spec_ref,
        rounds,
    })
}

pub fn load_release_manifest(path: &Path) -> Result<ReleaseManifest, SiteError> {
    let bytes = read_regular_bytes_capped(path, MAX_SITE_TEXT_FILE_BYTES)?;
    let manifest_sha256 = sha256_hex(&bytes);
    let text = String::from_utf8(bytes).map_err(|e| {
        SiteError::InvalidManifest(format!(
            "Release manifest {} is not UTF-8: {e}",
            path.display()
        ))
    })?;
    let val = JsonValue::parse(&text)
        .map_err(|e| SiteError::InvalidManifest(format!("Release manifest parse error: {e}")))?;
    let schema = val.get_u64("schema_version").unwrap_or(0);
    if schema != 1 {
        return Err(SiteError::InvalidManifest(format!(
            "Unsupported release manifest schema_version {schema}."
        )));
    }
    let label = path.display().to_string();
    let version = req_string(&val, "version", &label)?;
    let tag = req_string(&val, "tag", &label)?;
    let expected_tag = format!("v{version}");
    if tag != expected_tag {
        return Err(SiteError::InvalidManifest(format!(
            "Release manifest tag '{tag}' does not match expected '{expected_tag}'."
        )));
    }
    let published_at = req_string(&val, "published_at", &label)?;
    let mut artifacts = Vec::new();
    const ALLOWED_DL_PREFIX: &str = "https://github.com/SharbhDev/sharbh/releases/download/";
    for entry in val.get_array("artifacts").unwrap_or(&[]) {
        let filename = req_string(entry, "filename", &label)?;
        if filename.starts_with('.')
            || filename.contains('/')
            || filename.contains('\\')
            || filename.contains("..")
            || filename
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || crate::is_bidi_override(c))
        {
            return Err(SiteError::InvalidManifest(format!(
                "Unsafe release artifact filename '{filename}'."
            )));
        }
        let sha256 = req_string(entry, "sha256", &label)?;
        if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(SiteError::InvalidManifest(format!(
                "Release artifact '{filename}' has invalid SHA-256 '{sha256}' (expected 64 hex chars)."
            )));
        }
        let url = req_string(entry, "url", &label)?;
        if !url.starts_with(ALLOWED_DL_PREFIX)
            || url.contains("..")
            || url.contains('\\')
            || url.contains('@')
            || url
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || crate::is_bidi_override(c))
        {
            return Err(SiteError::InvalidManifest(format!(
                "Release artifact '{filename}' URL '{url}' must start with '{ALLOWED_DL_PREFIX}'."
            )));
        }
        artifacts.push(ReleaseArtifact {
            os: req_string(entry, "os", &label)?,
            arch: req_string(entry, "arch", &label)?,
            filename,
            bytes: entry.get_u64("bytes").unwrap_or(0),
            sha256,
            url,
        });
    }
    Ok(ReleaseManifest {
        version,
        tag,
        published_at,
        artifacts,
        manifest_sha256,
    })
}

pub fn strip_front_matter(md: &str) -> &str {
    let trimmed = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"));
    let Some(rest) = trimmed else {
        return md;
    };
    if let Some(pos) = rest.find("\n---\n") {
        &rest[pos + 5..]
    } else if let Some(pos) = rest.find("\n---\r\n") {
        &rest[pos + 6..]
    } else {
        md
    }
}

fn clean_inline_md(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            // Link [text](url) -> keep text only.
            if let Some(close_br) = chars[i + 1..].iter().position(|&c| c == ']') {
                let end_br = i + 1 + close_br;
                if end_br + 1 < chars.len()
                    && chars[end_br + 1] == '('
                    && let Some(close_paren) = chars[end_br + 2..].iter().position(|&c| c == ')')
                {
                    for ch in &chars[i + 1..end_br] {
                        if *ch != '`' && *ch != '*' {
                            out.push(*ch);
                        }
                    }
                    i = end_br + 2 + close_paren + 1;
                    continue;
                }
            }
        }
        let ch = chars[i];
        if ch != '`' && ch != '*' {
            out.push(ch);
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_summary(md: &str) -> String {
    let body = strip_front_matter(md);
    let mut in_fence = false;
    let mut in_html_comment = false;
    for raw_line in body.lines() {
        let line = raw_line.trim();
        if in_html_comment {
            if line.contains("-->") {
                in_html_comment = false;
            }
            continue;
        }
        if line.starts_with("<!--") {
            if !line.contains("-->") {
                in_html_comment = true;
            }
            continue;
        }
        if line.starts_with("```") || line.starts_with("````") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || line.is_empty() {
            continue;
        }
        if line.starts_with('#')
            || line.starts_with('|')
            || line.starts_with('>')
            || line.starts_with("---")
            || line.starts_with("* **")
            || line.starts_with("- **")
            || line.starts_with("![")
            || line.starts_with('<')
        {
            continue;
        }
        let cleaned = clean_inline_md(line);
        if cleaned.len() >= 18 {
            let trimmed = cleaned.trim_end_matches(|c: char| {
                matches!(c, ':' | ';' | ',' | '-') || c.is_whitespace()
            });
            return truncate_chars(trimmed, 150);
        }
    }
    "Canonical Sharbh specification and architecture documentation.".to_owned()
}

fn build_doc_page(slug: String, rel_path: String, source_dir: String, text: String) -> DocPage {
    let stripped = strip_front_matter(&text);
    let title = stripped
        .lines()
        .find_map(|l| l.strip_prefix("# ").map(|t| clean_inline_md(t.trim())))
        .unwrap_or_else(|| slug.clone());
    let summary = extract_summary(&text);
    DocPage {
        slug,
        title,
        rel_path,
        source_dir,
        summary,
        body_md: text,
    }
}

fn load_learn_handbooks(root: &Path) -> Result<BTreeMap<String, DocPage>, SiteError> {
    let mut out = BTreeMap::new();
    for slug in ["intern", "developer", "architect", "manager"] {
        let rel = format!("learn/{slug}.md");
        let path = root.join(&rel);
        if !path.is_file() {
            continue;
        }
        let text = read_regular_utf8_capped(&path, MAX_SITE_TEXT_FILE_BYTES)?;
        out.insert(
            slug.to_owned(),
            build_doc_page(slug.to_owned(), rel, "learn".to_owned(), text),
        );
    }
    Ok(out)
}

fn load_guide_docs(root: &Path) -> Result<Vec<DocPage>, SiteError> {
    let curated = [
        ("sharbh", "design/sharbh.md"),
        ("gtm", "design/gtm.md"),
        ("architecture", "design/architecture.md"),
        ("renderer", "design/renderer.md"),
        ("workflows", "design/workflows.md"),
        ("roadmap", "design/roadmap.md"),
        ("design-system", "brand/DESIGN.md"),
        ("iconography", "brand/ICONOGRAPHY.md"),
        ("fonts", "brand/fonts/README.md"),
        ("font-suite", "design/font.md"),
        ("agents", "AGENTS.md"),
    ];
    let mut out = Vec::new();
    for (slug, rel) in curated {
        let path = root.join(rel);
        if !path.is_file() {
            continue;
        }
        let text = read_regular_utf8_capped(&path, MAX_SITE_TEXT_FILE_BYTES)?;
        let source_dir = match rel.rsplit_once('/') {
            Some((dir, _)) => dir.to_owned(),
            None => String::new(),
        };
        out.push(build_doc_page(
            slug.to_owned(),
            rel.to_owned(),
            source_dir,
            text,
        ));
    }
    Ok(out)
}

fn scan_dir_md_docs(
    root: &Path,
    subdir: &str,
    skip_non_briefs: bool,
    only_numbered_adr: bool,
) -> Result<Vec<DocPage>, SiteError> {
    let dir = root.join(subdir);
    let mut rows = Vec::new();
    if !dir.is_dir() {
        return Ok(rows);
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".md") || name == "README.md" {
            continue;
        }
        if only_numbered_adr && !name.starts_with('0') {
            continue;
        }
        if skip_non_briefs
            && ((subdir == "research" && name == "protocol.md")
                || (subdir == "features" && name == "unified.md"))
        {
            continue;
        }
        let slug = name.trim_end_matches(".md").to_owned();
        let text = read_regular_utf8_capped(&path, MAX_SITE_TEXT_FILE_BYTES)?;
        rows.push(build_doc_page(
            slug,
            format!("{subdir}/{name}"),
            subdir.to_owned(),
            text,
        ));
    }
    rows.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(rows)
}

fn get_string_vec(val: &JsonValue, key: &str) -> Vec<String> {
    val.get_array(key)
        .unwrap_or(&[])
        .iter()
        .filter_map(|item| match item {
            JsonValue::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

fn req_string(val: &JsonValue, key: &str, ctx: &str) -> Result<String, SiteError> {
    val.get_str(key)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| SiteError::InvalidManifest(format!("{ctx}: missing required key '{key}'.")))
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_owned();
    }
    let prefix: String = s.chars().take(max_chars.saturating_sub(3)).collect();
    format!("{prefix}...")
}
