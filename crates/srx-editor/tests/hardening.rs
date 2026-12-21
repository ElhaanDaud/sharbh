//! Security hardening regression tests for `srx-editor` confined filesystem search reads.

use srx_editor::{FsWorkspaceSource, WorkspaceFileRead, WorkspaceSearchSource};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-editor-harden-{label}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn fs_workspace_source_rejects_bidi_and_traversal_paths() {
    let root = temp_dir("bidi");
    fs::write(root.join("ok.rs"), b"fn main() {}\n").unwrap_or_else(|e| panic!("write ok.rs: {e}"));

    let src = FsWorkspaceSource::new(&root).unwrap_or_else(|e| panic!("new source: {e}"));
    assert_eq!(
        src.read_file_capped("src/\u{202E}ok.rs", 1024),
        WorkspaceFileRead::NotFoundOrDenied
    );
    assert_eq!(
        src.read_file_capped("../secret", 1024),
        WorkspaceFileRead::NotFoundOrDenied
    );
    assert_eq!(
        src.read_file_capped("/etc/passwd", 1024),
        WorkspaceFileRead::NotFoundOrDenied
    );

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn fs_workspace_source_blocks_symlink_files_dirs_and_gitignore() {
    use std::os::unix::fs::symlink;

    let base = temp_dir("symlinks");
    let root = base.join("ws");
    let outside = base.join("outside");
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    fs::create_dir_all(&outside).unwrap_or_else(|e| panic!("mkdir outside: {e}"));

    let ok_file = root.join("ok.rs");
    fs::write(&ok_file, b"fn ok() {}\n").unwrap_or_else(|e| panic!("write ok.rs: {e}"));
    let outside_file = outside.join("secret.txt");
    fs::write(&outside_file, b"secret").unwrap_or_else(|e| panic!("write secret.txt: {e}"));
    let outside_ignore = outside.join("ignore");
    fs::write(&outside_ignore, b"*.rs\n").unwrap_or_else(|e| panic!("write ignore: {e}"));

    symlink(&outside_file, root.join("link.txt"))
        .unwrap_or_else(|e| panic!("symlink link.txt: {e}"));
    symlink(&outside, root.join("linkdir")).unwrap_or_else(|e| panic!("symlink linkdir: {e}"));
    symlink(&outside_ignore, root.join(".gitignore"))
        .unwrap_or_else(|e| panic!("symlink .gitignore: {e}"));

    let src = FsWorkspaceSource::new(&root).unwrap_or_else(|e| panic!("new source: {e}"));
    let walk = src
        .walk_candidates(100)
        .unwrap_or_else(|e| panic!("walk_candidates: {e}"));
    assert!(walk.skipped_symlinks >= 2);
    assert!(walk.gitignore_files.is_empty());
    assert!(walk.candidates.iter().any(|c| c.rel_path == "ok.rs"));

    assert_eq!(
        src.read_file_capped("link.txt", 1024),
        WorkspaceFileRead::SkippedSymlink
    );
    assert_eq!(
        src.read_file_capped("linkdir/secret.txt", 1024),
        WorkspaceFileRead::SkippedSymlink
    );

    let _ = fs::remove_dir_all(&base);
}
