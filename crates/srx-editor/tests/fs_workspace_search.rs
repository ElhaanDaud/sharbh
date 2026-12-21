//! Integration tests for confined pure-Rust `FsWorkspaceSource` and `search_workspace_fs`.

#![cfg(not(target_arch = "wasm32"))]

use srx_editor::{
    FsWorkspaceSource, GlobFilterSet, SearchQuery, WorkspaceFileRead, WorkspaceSearchConfig,
    WorkspaceSearchSource, search_workspace_fs,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn write_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    }
    fs::write(path, bytes).unwrap_or_else(|e| panic!("write failed: {e}"));
}

#[test]
fn fs_workspace_search_respects_gitignore_globs_binary_oversize_and_git_dir() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("sx-ed-w-{nanos}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir root: {e}"));

    write_file(&root.join(".gitignore"), b"ignored/\n*.log\n");
    write_file(&root.join("src/lib.rs"), b"pub fn a() { // sharbh_needle\n");
    write_file(
        &root.join("src/nested/.gitignore"),
        b"skip.txt\n!keep.log\n",
    );
    write_file(
        &root.join("src/nested/mod.rs"),
        b"pub fn b() { // sharbh_needle\n",
    );
    write_file(&root.join("src/nested/keep.log"), b"sharbh_needle\n");
    write_file(&root.join("src/nested/skip.txt"), b"sharbh_needle\n");
    write_file(&root.join("ignored/secret.rs"), b"sharbh_needle\n");
    write_file(&root.join("debug.log"), b"sharbh_needle\n");
    write_file(&root.join(".git/config"), b"sharbh_needle\n");
    write_file(&root.join(".hidden.rs"), b"sharbh_needle\n");
    write_file(&root.join("bin.dat"), b"\0sharbh_needle\n");
    write_file(
        &root.join("big.txt"),
        b"sharbh_needle_0123456789_extra_bytes_padding",
    );

    let cfg = WorkspaceSearchConfig {
        query: SearchQuery::literal("sharbh_needle"),
        max_file_bytes: 36,
        ..WorkspaceSearchConfig::default()
    };
    let report =
        search_workspace_fs(&root, &cfg).unwrap_or_else(|e| panic!("search_workspace_fs: {e}"));
    let matched: BTreeSet<&str> = report.matches.iter().map(|m| m.rel_path.as_str()).collect();
    assert!(matched.contains("src/lib.rs"), "matched={matched:?}");
    assert!(matched.contains("src/nested/mod.rs"), "matched={matched:?}");
    assert!(
        matched.contains("src/nested/keep.log"),
        "matched={matched:?}"
    );
    assert!(!matched.iter().any(|p| p.starts_with(".git/")));
    assert!(!matched.contains("ignored/secret.rs"));
    assert!(!matched.contains("debug.log"));
    assert!(!matched.contains("src/nested/skip.txt"));
    assert!(!matched.contains(".hidden.rs"));
    assert!(!matched.contains("bin.dat"));
    assert!(!matched.contains("big.txt"));

    assert!(report.stats.skipped_gitignore > 0);
    assert!(report.stats.skipped_hidden > 0);
    assert!(report.stats.skipped_binary > 0);
    assert!(report.stats.skipped_oversize > 0);

    // Glob include + exclude narrows strictly to src/lib.rs.
    let glob_cfg = WorkspaceSearchConfig {
        query: SearchQuery::literal("sharbh_needle"),
        filters: GlobFilterSet::from_patterns(&["src/**/*.rs", "!**/nested/**"]),
        max_file_bytes: 128,
        ..WorkspaceSearchConfig::default()
    };
    let glob_report = search_workspace_fs(&root, &glob_cfg)
        .unwrap_or_else(|e| panic!("glob search_workspace_fs: {e}"));
    let glob_matched: BTreeSet<&str> = glob_report
        .matches
        .iter()
        .map(|m| m.rel_path.as_str())
        .collect();
    assert_eq!(glob_matched, BTreeSet::from(["src/lib.rs"]));

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn fs_workspace_source_blocks_symlinks_traversal_and_truncates_deterministically() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("sx-ed-s-{nanos}"));
    let outside = std::env::temp_dir().join(format!("sx-ed-o-{nanos}"));
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir root: {e}"));
    fs::create_dir_all(&outside).unwrap_or_else(|e| panic!("mkdir outside: {e}"));

    let outside_file = outside.join("outside.txt");
    write_file(&outside_file, b"secret_outside");

    for name in ["e.txt", "b.txt", "d.txt", "a.txt", "c.txt"] {
        write_file(&root.join(name), b"hello_world");
    }
    let link_file = root.join("link_file.rs");
    let link_dir = root.join("link_dir");
    std::os::unix::fs::symlink(&outside_file, &link_file)
        .unwrap_or_else(|e| panic!("symlink file: {e}"));
    std::os::unix::fs::symlink(&outside, &link_dir).unwrap_or_else(|e| panic!("symlink dir: {e}"));

    // Symlink root must fail closed.
    assert!(FsWorkspaceSource::new(&link_dir).is_err());

    let source = FsWorkspaceSource::new(&root).unwrap_or_else(|e| panic!("new source: {e}"));

    // Deterministic lexicographical truncation at max_files=3.
    let truncated = source
        .walk_candidates(3)
        .unwrap_or_else(|e| panic!("walk 3: {e}"));
    assert!(truncated.truncated_files);
    let names: Vec<&str> = truncated
        .candidates
        .iter()
        .map(|c| c.rel_path.as_str())
        .collect();
    assert_eq!(names, vec!["a.txt", "b.txt", "c.txt"]);

    // Full walk skips both symlinks and never emits outside.txt.
    let full = source
        .walk_candidates(100)
        .unwrap_or_else(|e| panic!("walk 100: {e}"));
    assert!(!full.truncated_files);
    assert_eq!(full.skipped_symlinks, 2);
    assert!(
        full.candidates
            .iter()
            .all(|c| !c.rel_path.contains("outside"))
    );

    // Confined reads reject symlinks, traversal, absolute paths, NUL, and oversize files.
    assert_eq!(
        source.read_file_capped("link_file.rs", 1024),
        WorkspaceFileRead::SkippedSymlink
    );
    assert_eq!(
        source.read_file_capped("link_dir/outside.txt", 1024),
        WorkspaceFileRead::SkippedSymlink
    );
    for bad in [
        "../outside/outside.txt",
        "/etc/passwd",
        "a/../../outside.txt",
        "bad\0path",
    ] {
        assert_eq!(
            source.read_file_capped(bad, 1024),
            WorkspaceFileRead::NotFoundOrDenied,
            "bad={bad:?}"
        );
    }
    assert_eq!(
        source.read_file_capped("a.txt", 2),
        WorkspaceFileRead::Oversize
    );
    assert_eq!(
        source.read_file_capped("a.txt", 64),
        WorkspaceFileRead::Bytes(b"hello_world".to_vec())
    );

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}

#[test]
fn fs_workspace_source_hardening_rejects_symlink_gitignore_ctrl_root_and_bad_rel_paths() {
    assert!(FsWorkspaceSource::new("bad\nroot").is_err());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("sx-ed-h-r-{nanos}"));
    let outside = std::env::temp_dir().join(format!("sx-ed-h-o-{nanos}"));
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir root: {e}"));
    fs::create_dir_all(&outside).unwrap_or_else(|e| panic!("mkdir outside: {e}"));

    write_file(&root.join("a.txt"), b"alpha");
    let ext_gi = outside.join("ext.gitignore");
    write_file(&ext_gi, b"*.txt\n");

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&ext_gi, root.join(".gitignore"))
            .unwrap_or_else(|e| panic!("symlink gitignore: {e}"));
    }

    let source = FsWorkspaceSource::new(&root).unwrap_or_else(|e| panic!("new source: {e}"));

    // Zero max_files truncates immediately on a non-empty workspace.
    let zero_walk = source
        .walk_candidates(0)
        .unwrap_or_else(|e| panic!("walk 0: {e}"));
    assert!(zero_walk.truncated_files);
    assert!(zero_walk.candidates.is_empty());

    #[cfg(unix)]
    {
        let full = source
            .walk_candidates(10)
            .unwrap_or_else(|e| panic!("walk 10: {e}"));
        assert!(full.skipped_symlinks >= 1);
        assert!(full.gitignore_files.is_empty());
    }

    for bad in ["C:a.txt", "sub\\a.txt", "./a.txt", "a//b.txt"] {
        assert_eq!(
            source.read_file_capped(bad, 1024),
            WorkspaceFileRead::NotFoundOrDenied,
            "bad={bad:?}"
        );
    }

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}
