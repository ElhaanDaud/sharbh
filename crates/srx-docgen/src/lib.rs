pub mod check;
pub mod render;
pub mod scan;

use check::{Violation, collect_markdown_files, rel_path};
use render::sync_text;
use scan::{RepoFacts, scan_repo};
use std::fs;
use std::io;
use std::path::Path;

pub fn sync_repo(root: &Path) -> io::Result<(RepoFacts, Vec<String>)> {
    let facts = scan_repo(root)?;
    let files = collect_markdown_files(root)?;
    let mut modified = Vec::new();

    for path in files {
        let text = fs::read_to_string(&path)?;
        let (updated, changed) =
            sync_text(&text, &facts).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if changed {
            fs::write(&path, updated)?;
            modified.push(rel_path(root, &path));
        }
    }
    Ok((facts, modified))
}

pub fn check_all(root: &Path) -> io::Result<(RepoFacts, Vec<Violation>)> {
    let facts = scan_repo(root)?;
    let violations = check::check_repo(root, &facts)?;
    Ok((facts, violations))
}
