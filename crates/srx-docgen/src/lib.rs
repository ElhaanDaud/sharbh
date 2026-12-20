pub mod check;
pub mod deferred;
pub mod glossary;
pub mod render;
pub mod scan;
pub mod sha256;
pub mod tokens;

use check::{Violation, collect_markdown_files, is_header_required, rel_path};
use render::{sync_design_frontmatter, sync_text_with_options};
use scan::{RepoFacts, scan_repo};
use std::fs;
use std::io;
use std::path::Path;

pub fn sync_repo(root: &Path) -> io::Result<(RepoFacts, Vec<String>)> {
    let facts = scan_repo(root)?;
    let files = collect_markdown_files(root)?;
    let mut modified = Vec::new();

    for path in files {
        let rel = rel_path(root, &path);
        let text = fs::read_to_string(&path)?;
        let (stage_text, fm_changed) = if rel == "brand/DESIGN.md" {
            sync_design_frontmatter(&text, &facts)
        } else {
            (text, false)
        };
        let (updated, changed) =
            sync_text_with_options(&stage_text, &facts, is_header_required(&rel))
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if fm_changed || changed {
            fs::write(&path, updated)?;
            modified.push(rel);
        }
    }

    if let Some(Ok(tokens)) = facts.tokens.as_ref() {
        let gen_dir = root.join("brand/generated");
        fs::create_dir_all(&gen_dir)?;
        let tokens_rs_path = gen_dir.join("tokens.rs");
        let expected_rs = tokens.render_tokens_rs();
        let needs_write = match fs::read_to_string(&tokens_rs_path) {
            Ok(existing) => existing != expected_rs,
            Err(_) => true,
        };
        if needs_write {
            fs::write(&tokens_rs_path, expected_rs)?;
            modified.push("brand/generated/tokens.rs".to_owned());
        }

        let assets_dir = root.join("brand/assets");
        if assets_dir.is_dir() {
            let mut svgs = Vec::new();
            for entry in fs::read_dir(&assets_dir)? {
                let path = entry?.path();
                if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("svg") {
                    svgs.push(path);
                }
            }
            svgs.sort();
            for svg_path in svgs {
                let svg_text = fs::read_to_string(&svg_path)?;
                let (updated_svg, svg_changed) = tokens.sync_svg_palette_blocks(&svg_text);
                if svg_changed {
                    fs::write(&svg_path, updated_svg)?;
                    modified.push(rel_path(root, &svg_path));
                }
            }
        }
    }

    Ok((facts, modified))
}

pub fn check_all(root: &Path) -> io::Result<(RepoFacts, Vec<Violation>)> {
    let facts = scan_repo(root)?;
    let violations = check::check_repo(root, &facts)?;
    Ok((facts, violations))
}
