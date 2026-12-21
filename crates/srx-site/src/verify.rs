use crate::cli::{BuildMode, SiteTarget};
use crate::error::SiteError;
use flate2::Compression;
use flate2::GzBuilder;
use srx_docgen::check::check_public_jargon_text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

pub const TOOLS_GZIP_HARD_CAP: usize = 153_600;
pub const PAGE_GZIP_HARD_CAP: usize = 153_600;
pub const GH_PAGES_MAX_BYTES: u64 = 25 * 1024 * 1024;
pub const GH_PAGES_FULL_MAX_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct VerifyStats {
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub tools_page_gzip_bytes: usize,
    pub total_bytes: u64,
    pub broken_link_count: usize,
}

pub fn deterministic_gzip_len(bytes: &[u8]) -> Result<usize, SiteError> {
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .operating_system(0)
        .write(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    let out = encoder.finish()?;
    Ok(out.len())
}

pub fn verify_site(
    repo_root: &Path,
    out_dir: &Path,
    target: SiteTarget,
    mode: BuildMode,
    base_path: &str,
) -> Result<VerifyStats, SiteError> {
    let repo_js = count_repo_js_files(repo_root)?;
    if repo_js > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Repository contains {repo_js} tracked .js file(s)."
        )));
    }

    let mut js_count = 0usize;
    let mut wasm_count = 0usize;
    let mut total_bytes = 0u64;
    let mut html_files = Vec::new();
    walk_out(
        out_dir,
        &mut js_count,
        &mut wasm_count,
        &mut total_bytes,
        &mut html_files,
    )?;

    if js_count > 0 || wasm_count > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Static output contains {js_count} .js and {wasm_count} .wasm file(s); expected 0."
        )));
    }

    match target {
        SiteTarget::GhPages => {
            if !out_dir.join(".nojekyll").is_file() {
                return Err(SiteError::SecurityViolation(
                    "gh-pages output missing .nojekyll.".to_owned(),
                ));
            }
            let (limit_bytes, limit_mb) = match mode {
                BuildMode::Slim => (GH_PAGES_MAX_BYTES, 25),
                BuildMode::Full => (GH_PAGES_FULL_MAX_BYTES, 32),
            };
            if total_bytes >= limit_bytes {
                return Err(SiteError::BudgetExceeded(format!(
                    "gh-pages output size {total_bytes} bytes exceeds {limit_mb} MB limit."
                )));
            }
        }
        SiteTarget::Website => {
            let headers_path = out_dir.join("_headers");
            if !headers_path.is_file() {
                return Err(SiteError::SecurityViolation(
                    "website output missing Cloudflare _headers file.".to_owned(),
                ));
            }
            let headers = fs::read_to_string(&headers_path)?;
            for required in [
                "script-src 'none'",
                "frame-ancestors 'none'",
                "form-action 'none'",
                "X-Frame-Options: DENY",
            ] {
                if !headers.contains(required) {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers missing required directive '{required}'."
                    )));
                }
            }
        }
    }

    // Fail on duplicate @keyframes declarations in emitted CSS.
    for css_name in ["assets/site.css", "assets/studio.css"] {
        let css_path = out_dir.join(css_name);
        if css_path.is_file() {
            let css = fs::read_to_string(&css_path)?;
            check_duplicate_keyframes(&css_path, &css)?;
        }
    }

    let mut broken = 0usize;
    let mut seen_titles: HashMap<String, String> = HashMap::new();
    for path in &html_files {
        let bytes = fs::read(path)?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let lower = html.to_ascii_lowercase();
        for banned in [
            "<script",
            "href=\"javascript:",
            "src=\"javascript:",
            "action=\"javascript:",
            "formaction=\"javascript:",
            "<iframe",
            "<object",
            "onerror=",
            "onload=",
            "onclick=",
            "style=\"",
        ] {
            if lower.contains(banned) {
                return Err(SiteError::SecurityViolation(format!(
                    "{}: forbidden token '{banned}' detected.",
                    path.display()
                )));
            }
        }
        check_external_assets(path, &html)?;
        check_img_dimensions(path, &html)?;
        check_internal_links(out_dir, path, &html, base_path, &mut broken)?;

        let rel_out = path
            .strip_prefix(out_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        let gz_len = deterministic_gzip_len(&bytes)?;
        if gz_len > PAGE_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds {PAGE_GZIP_HARD_CAP} B cap."
            )));
        }

        if rel_out != "404.html"
            && let Some(title) = extract_title(&html)
            && let Some(prev) = seen_titles.insert(title.clone(), rel_out.clone())
        {
            return Err(SiteError::InvalidManifest(format!(
                "Duplicate <title> '{title}' in '{prev}' and '{rel_out}'."
            )));
        }

        let is_raw_corpus_page = rel_out.starts_with("docs/")
            || rel_out.starts_with("specs/")
            || rel_out.starts_with("adr/")
            || rel_out.starts_with("features/")
            || rel_out.starts_with("guides/")
            || rel_out.starts_with("audit/")
            || rel_out.starts_with("tools/")
            || rel_out.starts_with("matrix/")
            || rel_out.starts_with("roadmap/")
            || rel_out.starts_with("research/");
        if !is_raw_corpus_page {
            let visible = strip_style_and_svg(&html);
            let jargon = check_public_jargon_text(&rel_out, &visible);
            if let Some(first) = jargon.first() {
                return Err(SiteError::SecurityViolation(format!(
                    "{}:{} [{}] {}",
                    first.file, first.line, first.code, first.message
                )));
            }
            if contains_banned_prx_token(&visible) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden legacy prefix 'prx' detected in visible text."
                )));
            }
        }
    }

    if broken > 0 {
        return Err(SiteError::BrokenLink(format!(
            "Found {broken} broken internal link(s)."
        )));
    }

    let tools_path = out_dir.join("tools/index.html");
    let tools_gzip = if tools_path.is_file() {
        let bytes = fs::read(&tools_path)?;
        let gz = deterministic_gzip_len(&bytes)?;
        if gz > TOOLS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "/tools/index.html gzip size {gz} B exceeds {TOOLS_GZIP_HARD_CAP} B cap."
            )));
        }
        gz
    } else {
        0
    };

    Ok(VerifyStats {
        js_file_count: repo_js + js_count,
        wasm_file_count: wasm_count,
        tools_page_gzip_bytes: tools_gzip,
        total_bytes,
        broken_link_count: broken,
    })
}

fn count_repo_js_files(repo_root: &Path) -> Result<usize, SiteError> {
    if repo_root.join(".git").exists()
        && let Ok(out) = Command::new("git")
            .args(["ls-files", "*.js"])
            .current_dir(repo_root)
            .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        return Ok(text.lines().filter(|l| !l.trim().is_empty()).count());
    }
    Ok(0)
}

fn walk_out(
    dir: &Path,
    js_count: &mut usize,
    wasm_count: &mut usize,
    total_bytes: &mut u64,
    html_files: &mut Vec<std::path::PathBuf>,
) -> Result<(), SiteError> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = entry.metadata()?;
        if meta.is_dir() {
            walk_out(&path, js_count, wasm_count, total_bytes, html_files)?;
        } else if meta.is_file() {
            *total_bytes += meta.len();
            match path.extension().and_then(|e| e.to_str()) {
                Some("js") | Some("mjs") => *js_count += 1,
                Some("wasm") => *wasm_count += 1,
                Some("html") => html_files.push(path),
                _ => {}
            }
        }
    }
    Ok(())
}

fn check_external_assets(path: &Path, html: &str) -> Result<(), SiteError> {
    for attr in ["src=\"", "srcset=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            if let Some(end) = after.find('"') {
                let val = &after[..end];
                let lower = val.to_ascii_lowercase();
                if lower.starts_with("http://") || lower.starts_with("https://") {
                    return Err(SiteError::SecurityViolation(format!(
                        "{}: external asset reference '{val}'.",
                        path.display()
                    )));
                }
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    Ok(())
}

fn check_internal_links(
    out_dir: &Path,
    page_path: &Path,
    html: &str,
    base_path: &str,
    broken: &mut usize,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut checked: HashSet<String> = HashSet::new();
    for attr in ["href=\"", "src=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let raw = &after[..end];
            rest = &after[end + 1..];
            if raw.is_empty()
                || raw.starts_with('#')
                || raw.starts_with("http://")
                || raw.starts_with("https://")
                || raw.starts_with("mailto:")
            {
                continue;
            }
            let path_part = raw.split(['#', '?']).next().unwrap_or(raw);
            if !checked.insert(path_part.to_owned()) {
                continue;
            }
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            let rel = stripped.trim_start_matches('/');
            let exists = if rel.is_empty() {
                out_dir.join("index.html").is_file()
            } else if rel.ends_with('/') {
                out_dir.join(rel).join("index.html").is_file()
            } else {
                out_dir.join(rel).is_file() || out_dir.join(rel).join("index.html").is_file()
            };
            if !exists {
                eprintln!("BROKEN LINK in {}: '{raw}'", page_path.display());
                *broken += 1;
            }
        }
    }
    Ok(())
}

fn strip_style_and_svg(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let next_style = rest.find("<style");
        let next_svg = rest.find("<svg");
        let cut = match (next_style, next_svg) {
            (Some(a), Some(b)) => Some((a.min(b), if a <= b { "</style>" } else { "</svg>" })),
            (Some(a), None) => Some((a, "</style>")),
            (None, Some(b)) => Some((b, "</svg>")),
            (None, None) => None,
        };
        if let Some((start, end_tag)) = cut {
            out.push_str(&rest[..start]);
            if let Some(end_pos) = rest[start..].find(end_tag) {
                rest = &rest[start + end_pos + end_tag.len()..];
            } else {
                break;
            }
        } else {
            out.push_str(rest);
            break;
        }
    }
    out
}

fn check_duplicate_keyframes(path: &Path, css: &str) -> Result<(), SiteError> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut rest = css;
    while let Some(pos) = rest.find("@keyframes ") {
        let after = &rest[pos + 11..];
        let name: String = after
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !name.is_empty() && !seen.insert(name.clone()) {
            return Err(SiteError::InvalidManifest(format!(
                "{}: duplicate @keyframes '{name}'.",
                path.display()
            )));
        }
        rest = after;
    }
    Ok(())
}

fn check_img_dimensions(path: &Path, html: &str) -> Result<(), SiteError> {
    let mut rest = html;
    while let Some(pos) = rest.find("<img ") {
        let after = &rest[pos + 5..];
        let Some(gt) = after.find('>') else { break };
        let attrs = &after[..gt];
        let has_w = has_integer_attr(attrs, "width=\"");
        let has_h = has_integer_attr(attrs, "height=\"");
        if !has_w || !has_h {
            return Err(SiteError::InvalidManifest(format!(
                "{}: <img> missing integer width/height attributes: <img {attrs}>",
                path.display()
            )));
        }
        rest = &after[gt + 1..];
    }
    Ok(())
}

fn has_integer_attr(attrs: &str, needle: &str) -> bool {
    let Some(pos) = attrs.find(needle) else {
        return false;
    };
    let rest = &attrs[pos + needle.len()..];
    let Some(end) = rest.find('"') else {
        return false;
    };
    let val = &rest[..end];
    !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit())
}

fn extract_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + 7;
    let end = html[start..].find("</title>")?;
    Some(html[start..start + end].trim().to_owned())
}

fn contains_banned_prx_token(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    while let Some(pos) = lower[i..].find("prx") {
        let abs = i + pos;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let next_idx = abs + 3;
        let next_ok = next_idx >= bytes.len() || !bytes[next_idx].is_ascii_alphanumeric();
        if prev_ok && next_ok {
            return true;
        }
        i = abs + 3;
    }
    false
}
