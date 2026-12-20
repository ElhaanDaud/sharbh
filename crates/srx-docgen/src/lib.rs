pub mod check;
pub mod deferred;
pub mod glossary;
pub mod render;
pub mod scan;

use check::{Violation, collect_markdown_files, is_header_required, rel_path};
use render::sync_text_with_options;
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
        let (updated, changed) = sync_text_with_options(&text, &facts, is_header_required(&rel))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if changed {
            fs::write(&path, updated)?;
            modified.push(rel);
        }
    }
    Ok((facts, modified))
}

pub fn check_all(root: &Path) -> io::Result<(RepoFacts, Vec<Violation>)> {
    let facts = scan_repo(root)?;
    let violations = check::check_repo(root, &facts)?;
    Ok((facts, violations))
}
