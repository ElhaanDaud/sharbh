use crate::render::{
    SYNC_END_PREFIX, SYNC_START_PREFIX, parse_marker_id, render_block, update_fence,
};
use crate::scan::RepoFacts;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub file: String,
    pub line: usize,
    pub code: &'static str,
    pub message: String,
}

const SKIP_DIRS: &[&str] = &[
    ".git", "target", "dist", "opencode", "orca", "rscode", "mycelium", "trinity", "yantra", "plan",
];

const PUBLIC_DOCS: &[&str] = &[
    "README.md",
    "CONTRIBUTING.md",
    "SUPPORT.md",
    "SECURITY.md",
    "GOVERNANCE.md",
    "MAINTAINERS.md",
    "CONDUCT.md",
];

const STYLE_STRICT_DOCS: &[&str] = &[
    "README.md",
    "CONTRIBUTING.md",
    "SUPPORT.md",
    "SECURITY.md",
    "GOVERNANCE.md",
    "MAINTAINERS.md",
    "CONDUCT.md",
    "DEFERRED.md",
    "design/INDEX.md",
    "adr/README.md",
    "specs/README.md",
    "features/README.md",
    "research/README.md",
    "scripts/README.md",
];

const HEADER_DIRS: &[&str] = &["design", "brand", "specs", "adr", "features", "research"];

pub fn check_repo(root: &Path, facts: &RepoFacts) -> io::Result<Vec<Violation>> {
    let mut violations = Vec::new();
    let mut heading_cache: HashMap<PathBuf, HashSet<String>> = HashMap::new();

    // 1. Dossier verdict integrity.
    for missing in &facts.dossiers.missing_verdict_paths {
        violations.push(Violation {
            file: missing.clone(),
            line: 1,
            code: "DOSSIER_VERDICT",
            message: "Missing canonical verdict (Supersede, Foundation, Interop, or Disqualified)."
                .to_owned(),
        });
    }

    // 1b. Standalone crate manifest version parity with VERSION.
    check_crate_versions(root, &facts.version, &mut violations)?;

    // 1b2. Enforce pure-Rust tooling (no shell or PowerShell scripts under scripts/).
    check_no_shell_scripts(root, &mut violations)?;

    // 1c. Load project STE-100 glossary (falls back to built-in defaults on error).
    let glossary = match crate::glossary::load_glossary(root) {
        Ok(g) => g,
        Err(msg) => {
            violations.push(Violation {
                file: ".srx/ste-glossary.toml".to_owned(),
                line: 1,
                code: "GLOSSARY_PARSE",
                message: msg,
            });
            crate::glossary::SteGlossary::default()
        }
    };

    // 2. Check all authored markdown files for sync blocks, headers, links, Mermaid, arXiv, style.
    let all_md = collect_markdown_files(root)?;
    for path in all_md {
        let rel = rel_path(root, &path);
        let text = fs::read_to_string(&path)?;

        check_sync_blocks(&rel, &text, facts, &mut violations);

        if is_header_required(&rel) {
            check_header(&rel, &text, &facts.version, &mut violations);
        }

        if is_core_doc(&rel) {
            check_links_and_anchors(
                root,
                &path,
                &rel,
                &text,
                &mut heading_cache,
                &mut violations,
            );
            check_mermaid(&rel, &text, &mut violations);
            check_bare_arxiv(&rel, &text, &mut violations);
        }

        if PUBLIC_DOCS.contains(&rel.as_str()) {
            check_public_jargon(&rel, &text, &mut violations);
        }

        if STYLE_STRICT_DOCS.contains(&rel.as_str()) {
            check_forbidden_style(&rel, &text, &glossary, &mut violations);
        }

        if rel == "DEFERRED.md" {
            let (_report, issues) = crate::deferred::parse_deferred_md(&text);
            for issue in issues {
                violations.push(Violation {
                    file: rel.clone(),
                    line: issue.line,
                    code: "DEFERRED_FORMAT",
                    message: issue.message,
                });
            }
        }
    }

    violations.sort_by(|a, b| a.file.cmp(&b.file).then_with(|| a.line.cmp(&b.line)));
    Ok(violations)
}

fn check_no_shell_scripts(root: &Path, out: &mut Vec<Violation>) -> io::Result<()> {
    let dir = root.join("scripts");
    if !dir.is_dir() {
        return Ok(());
    }
    let mut forbidden = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".sh") || name.ends_with(".bash") || name.ends_with(".ps1") {
            forbidden.push(format!("scripts/{name}"));
        }
    }
    forbidden.sort();
    for rel in forbidden {
        out.push(Violation {
            file: rel,
            line: 1,
            code: "SHELL_SCRIPT_FORBIDDEN",
            message: "Remove shell or PowerShell script from scripts/. Use pure Rust in crates/srx-xtask.".to_owned(),
        });
    }
    Ok(())
}

fn check_crate_versions(root: &Path, version: &str, out: &mut Vec<Violation>) -> io::Result<()> {
    let crates_dir = root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(());
    }
    let mut manifests = Vec::new();
    for entry in fs::read_dir(&crates_dir)? {
        let entry = entry?;
        let manifest = entry.path().join("Cargo.toml");
        if manifest.is_file() {
            manifests.push(manifest);
        }
    }
    manifests.sort();

    for manifest in manifests {
        let rel = rel_path(root, &manifest);
        let text = fs::read_to_string(&manifest)?;
        let mut in_package = false;
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_package = trimmed == "[package]";
                continue;
            }
            if !in_package {
                continue;
            }
            if trimmed.starts_with("version.workspace") {
                break;
            }
            if let Some((_, rhs)) = trimmed.split_once('=')
                && trimmed.split('=').next().map(str::trim) == Some("version")
            {
                let found = rhs.trim().trim_matches('"');
                if found != version {
                    out.push(Violation {
                        file: rel.clone(),
                        line: idx + 1,
                        code: "CRATE_VERSION_DRIFT",
                        message: format!(
                            "Crate version `{found}` does not match VERSION (`{version}`)."
                        ),
                    });
                }
                break;
            }
        }
    }
    Ok(())
}

pub fn collect_markdown_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    walk_dir(root, root, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_dir(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if SKIP_DIRS.contains(&name_str.as_ref()) {
                continue;
            }
            walk_dir(root, &path, out)?;
        } else if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            let _ = root;
            out.push(path);
        }
    }
    Ok(())
}

pub fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn is_header_required(rel: &str) -> bool {
    if rel == "scripts/README.md" || rel == "DEFERRED.md" {
        return true;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    parts.len() == 2 && HEADER_DIRS.contains(&parts[0]) && parts[1].ends_with(".md")
}

fn is_core_doc(rel: &str) -> bool {
    if !rel.contains('/') {
        return true;
    }
    is_header_required(rel)
}

fn check_sync_blocks(rel: &str, text: &str, facts: &RepoFacts, out: &mut Vec<Violation>) {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut in_fence = false;
    let mut fence_marker = String::new();
    let mut i = 0;
    while i < lines.len() {
        if update_fence(lines[i], &mut in_fence, &mut fence_marker) || in_fence {
            i += 1;
            continue;
        }
        let trimmed = lines[i].trim();
        if let Some(id) = parse_marker_id(trimmed, SYNC_START_PREFIX) {
            let Some(expected) = render_block(&id, facts) else {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: i + 1,
                    code: "SYNC_UNKNOWN_ID",
                    message: format!("Unknown sync block id: {id}"),
                });
                i += 1;
                continue;
            };
            let end_marker = format!("{SYNC_END_PREFIX}{id} -->");
            let mut j = i + 1;
            let mut body = Vec::new();
            let mut found = false;
            while j < lines.len() {
                if lines[j].trim() == end_marker {
                    found = true;
                    break;
                }
                body.push(lines[j]);
                j += 1;
            }
            if !found {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: i + 1,
                    code: "SYNC_UNCLOSED",
                    message: format!("Unclosed sync block: {id}"),
                });
                break;
            }
            if body.join("\n") != expected {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: i + 1,
                    code: "SYNC_DRIFT",
                    message: format!("Sync block `{id}` is stale. Run `cargo xtask docs sync`."),
                });
            }
            i = j + 1;
            continue;
        }
        i += 1;
    }
}

fn check_header(rel: &str, text: &str, version: &str, out: &mut Vec<Violation>) {
    let mut in_fence = false;
    let mut fence_marker = String::new();
    let mut head: Vec<(usize, &str)> = Vec::new();
    for (idx, line) in text.lines().take(20).enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        head.push((idx + 1, line));
    }
    let has_h1 = head.iter().any(|(_, l)| l.starts_with("# "));
    if !has_h1 {
        out.push(Violation {
            file: rel.to_owned(),
            line: 1,
            code: "HEADER_MISSING",
            message: "Missing `# Title` heading in top 20 lines.".to_owned(),
        });
    }

    for (key, label) in [
        ("* **Author:**", "Author"),
        ("* **Version:**", "Version"),
        ("* **Status:**", "Status"),
        ("* **Standard:**", "Standard"),
    ] {
        if !head.iter().any(|(_, l)| l.starts_with(key)) {
            out.push(Violation {
                file: rel.to_owned(),
                line: 1,
                code: "HEADER_MISSING",
                message: format!("Missing canonical `{label}` header field."),
            });
        }
    }

    let expected_ver = format!("* **Version:** `{version}`");
    for (line_no, line) in head {
        if line.starts_with("* **Version:**") && !line.starts_with(&expected_ver) {
            out.push(Violation {
                file: rel.to_owned(),
                line: line_no,
                code: "HEADER_STALE",
                message: format!("Header Version does not match VERSION (`{version}`)."),
            });
        }
        if line.contains("Full Vision Induction (release slicing deferred)") {
            out.push(Violation {
                file: rel.to_owned(),
                line: line_no,
                code: "HEADER_STALE",
                message: "Remove stale `Full Vision Induction (release slicing deferred)` phase."
                    .to_owned(),
            });
        }
        if line.contains("MIT OR Apache-2.0") && line.contains("core") {
            out.push(Violation {
                file: rel.to_owned(),
                line: line_no,
                code: "HEADER_STALE",
                message: "Core Sharbh license is `MIT`, not `MIT OR Apache-2.0`.".to_owned(),
            });
        }
    }
}

fn check_links_and_anchors(
    root: &Path,
    file: &Path,
    rel: &str,
    text: &str,
    heading_cache: &mut HashMap<PathBuf, HashSet<String>>,
    out: &mut Vec<Violation>,
) {
    let parent = file.parent().unwrap_or(root);
    let mut in_fence = false;
    let mut fence_marker = String::new();

    for (idx, line) in text.lines().enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        let cleaned = strip_inline_code(line);
        let mut targets = Vec::new();
        collect_markdown_links(&cleaned, &mut targets);
        collect_html_links(&cleaned, &mut targets);

        for target in targets {
            let t = target.trim();
            if t.is_empty()
                || t.starts_with("http://")
                || t.starts_with("https://")
                || t.starts_with("mailto:")
                || t.starts_with("file://")
                || t.starts_with("data:")
            {
                continue;
            }
            let (path_part, anchor_part) = match t.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (t, None),
            };
            let dest = if path_part.is_empty() {
                file.to_path_buf()
            } else {
                parent.join(path_part)
            };
            if !path_part.is_empty() && !dest.exists() {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: idx + 1,
                    code: "BROKEN_LINK",
                    message: format!("Broken relative link: `{t}`"),
                });
                continue;
            }
            if let Some(anchor) = anchor_part
                && !anchor.is_empty()
                && dest.is_file()
                && dest.extension().and_then(|e| e.to_str()) == Some("md")
            {
                let slugs = get_or_load_headings(&dest, heading_cache);
                if !slugs.contains(anchor) {
                    out.push(Violation {
                        file: rel.to_owned(),
                        line: idx + 1,
                        code: "BROKEN_ANCHOR",
                        message: format!("Anchor `#{anchor}` not found in `{t}`"),
                    });
                }
            }
        }
    }
}

fn get_or_load_headings<'a>(
    path: &Path,
    cache: &'a mut HashMap<PathBuf, HashSet<String>>,
) -> &'a HashSet<String> {
    let key = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    cache.entry(key).or_insert_with(|| {
        let mut slugs = HashSet::new();
        let Ok(text) = fs::read_to_string(path) else {
            return slugs;
        };
        let mut in_fence = false;
        let mut fence_marker = String::new();
        for line in text.lines() {
            if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
                continue;
            }
            let trimmed = line.trim();
            if trimmed.starts_with('#') {
                let heading = trimmed.trim_start_matches('#').trim();
                let s = slugify(heading);
                if !s.is_empty() {
                    slugs.insert(s);
                }
            }
            for tag in ["<h1", "<h2", "<h3", "<h4"] {
                if let Some(pos) = trimmed.find(tag)
                    && let Some(gt) = trimmed[pos..].find('>')
                {
                    let inner_start = pos + gt + 1;
                    let close = format!("</{}", &tag[1..]);
                    if let Some(end) = trimmed[inner_start..].find(&close) {
                        let s = slugify(&trimmed[inner_start..inner_start + end]);
                        if !s.is_empty() {
                            slugs.insert(s);
                        }
                    }
                }
            }
        }
        slugs
    })
}

pub fn slugify(heading: &str) -> String {
    let mut no_tags = String::with_capacity(heading.len());
    let mut in_tag = false;
    for ch in heading.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => no_tags.push(ch),
            _ => {}
        }
    }
    let mut out = String::new();
    for ch in no_tags.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch.is_whitespace() {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

fn check_mermaid(rel: &str, text: &str, out: &mut Vec<Violation>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut in_fence = false;
    let mut fence_marker = String::new();
    let mut i = 0;
    while i < lines.len() {
        let was_in_fence = in_fence;
        let toggled = update_fence(lines[i], &mut in_fence, &mut fence_marker);
        if !was_in_fence && toggled {
            let trimmed = lines[i].trim_start();
            let info = trimmed[fence_marker.len()..].trim();
            if info == "mermaid" {
                let start = i + 1;
                let mut j = i + 1;
                let mut first_non_empty: Option<(usize, &str)> = None;
                while j < lines.len() {
                    if update_fence(lines[j], &mut in_fence, &mut fence_marker) && !in_fence {
                        break;
                    }
                    let l = lines[j].trim();
                    if first_non_empty.is_none() && !l.is_empty() {
                        first_non_empty = Some((j + 1, l));
                    }
                    check_mermaid_label_chars(rel, j + 1, lines[j], out);
                    j += 1;
                }
                match first_non_empty {
                    Some((_, decl))
                        if decl.starts_with("flowchart TD") || decl.starts_with("flowchart LR") => {
                    }
                    Some((ln, decl)) => out.push(Violation {
                        file: rel.to_owned(),
                        line: ln,
                        code: "MERMAID_INVALID",
                        message: format!(
                            "Mermaid must start with `flowchart TD` or `flowchart LR`: `{decl}`"
                        ),
                    }),
                    None => out.push(Violation {
                        file: rel.to_owned(),
                        line: start,
                        code: "MERMAID_INVALID",
                        message: "Empty Mermaid diagram block.".to_owned(),
                    }),
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
}

fn check_mermaid_label_chars(rel: &str, line_no: usize, line: &str, out: &mut Vec<Violation>) {
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        let label = &after[..end];
        if label.contains('<') || label.contains('>') {
            out.push(Violation {
                file: rel.to_owned(),
                line: line_no,
                code: "MERMAID_INVALID",
                message: format!("Mermaid label contains `<` or `>`: `{label}`"),
            });
        }
        rest = &after[end + 1..];
    }
}

fn check_bare_arxiv(rel: &str, text: &str, out: &mut Vec<Violation>) {
    let mut in_fence = false;
    let mut fence_marker = String::new();
    for (idx, line) in text.lines().enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        if contains_bare_arxiv_id(line) {
            out.push(Violation {
                file: rel.to_owned(),
                line: idx + 1,
                code: "BARE_ARXIV_ID",
                message: "Write arXiv IDs as clickable links to `https://arxiv.org/abs/<id>`."
                    .to_owned(),
            });
        }
    }
}

fn contains_bare_arxiv_id(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 9 < bytes.len() {
        let is_pattern = bytes[i].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2].is_ascii_digit()
            && bytes[i + 3].is_ascii_digit()
            && bytes[i + 4] == b'.'
            && bytes[i + 5].is_ascii_digit()
            && bytes[i + 6].is_ascii_digit()
            && bytes[i + 7].is_ascii_digit()
            && bytes[i + 8].is_ascii_digit()
            && bytes[i + 9].is_ascii_digit();
        if is_pattern {
            let before_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let prefix = &line[..i];
            let linked_url = prefix.ends_with("arxiv.org/abs/")
                || prefix.ends_with("arxiv.org/pdf/")
                || is_inside_doi_prefix(prefix);
            let in_md_link_text = prefix.ends_with('[') || prefix.ends_with("[`");
            let mut end = i + 10;
            if end + 1 < bytes.len() && bytes[end] == b'v' && bytes[end + 1].is_ascii_digit() {
                end += 2;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
            }
            let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
            if before_ok && after_ok && !linked_url {
                let after = &line[end..];
                let closes_to_arxiv = (in_md_link_text
                    && (after.starts_with("](https://arxiv.org/abs/")
                        || after.starts_with("`](https://arxiv.org/abs/")))
                    || (prefix.contains('[') && after.contains("](https://arxiv.org/abs/"));
                if !closes_to_arxiv {
                    return true;
                }
            }
            i += 10;
            continue;
        }
        i += 1;
    }
    false
}

fn is_inside_doi_prefix(prefix: &str) -> bool {
    let token = prefix
        .rsplit(|c: char| c.is_whitespace() || matches!(c, '[' | '(' | '`' | '"' | '\''))
        .next()
        .unwrap_or("");
    token.starts_with("10.") || token.starts_with("https://doi.org/10.")
}

pub fn check_public_jargon_text(rel: &str, text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    check_public_jargon(rel, text, &mut out);
    out
}

fn check_public_jargon(rel: &str, text: &str, out: &mut Vec<Violation>) {
    let mut in_fence = false;
    let mut fence_marker = String::new();
    let banned = [
        "egm",
        "goldfish",
        "egm-draft",
        "egm-review",
        "egm-brainstorm",
        "full vision induction",
    ];
    for (idx, line) in text.lines().enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        let lower = line.to_lowercase();
        for term in banned {
            if contains_word(&lower, term) {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: idx + 1,
                    code: "PUBLIC_JARGON",
                    message: format!("Remove internal workflow term `{term}` from public doc."),
                });
            }
        }
    }
}

fn check_forbidden_style(
    rel: &str,
    text: &str,
    glossary: &crate::glossary::SteGlossary,
    out: &mut Vec<Violation>,
) {
    let mut in_fence = false;
    let mut fence_marker = String::new();
    let mut in_paper_catalog = false;
    let contractions = ["don't", "won't", "can't", "it's", "isn't", "aren't"];
    for (idx, line) in text.lines().enumerate() {
        if update_fence(line, &mut in_fence, &mut fence_marker) || in_fence {
            continue;
        }
        if rel == "research/README.md" {
            let trimmed = line.trim();
            if trimmed.starts_with("## Master Paper Catalog") {
                in_paper_catalog = true;
                continue;
            } else if trimmed.starts_with("## ") {
                in_paper_catalog = false;
            }
            if in_paper_catalog && trimmed.starts_with("| [`") {
                continue;
            }
        }
        let cleaned = strip_inline_code(line).to_lowercase();
        for term in contractions {
            if contains_word(&cleaned, term) {
                out.push(Violation {
                    file: rel.to_owned(),
                    line: idx + 1,
                    code: "FORBIDDEN_STYLE",
                    message: format!("Forbidden ASD-STE100 term `{term}`."),
                });
            }
        }
        for term in &glossary.banned_terms {
            if contains_word(&cleaned, term) {
                let message = if let Some(repl) = glossary.replacements.get(term) {
                    format!("Forbidden ASD-STE100 term `{term}` (use `{repl}` instead).")
                } else {
                    format!("Forbidden ASD-STE100 term `{term}`.")
                };
                out.push(Violation {
                    file: rel.to_owned(),
                    line: idx + 1,
                    code: "FORBIDDEN_STYLE",
                    message,
                });
            }
        }
    }
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let prev_ok = abs == 0
            || !haystack[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        let next_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn collect_markdown_links(line: &str, out: &mut Vec<String>) {
    let mut rest = line;
    while let Some(pos) = rest.find("](") {
        let after = &rest[pos + 2..];
        let mut depth = 0usize;
        let mut end = None;
        for (i, ch) in after.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' if depth == 0 => {
                    end = Some(i);
                    break;
                }
                ')' => depth -= 1,
                _ => {}
            }
        }
        if let Some(end_idx) = end {
            let raw = after[..end_idx].trim();
            let target = raw.split_whitespace().next().unwrap_or("");
            if !target.is_empty() {
                out.push(target.to_owned());
            }
            rest = &after[end_idx + 1..];
        } else {
            break;
        }
    }
}

fn collect_html_links(line: &str, out: &mut Vec<String>) {
    for attr in ["href=\"", "src=\""] {
        let mut rest = line;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            if let Some(end) = after.find('"') {
                out.push(after[..end].to_owned());
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
}
