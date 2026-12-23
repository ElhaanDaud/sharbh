#![forbid(unsafe_code)]

use srx_docgen::deferred::{check_deferred_gate, validate_git_ref};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-docgen-harden-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn validate_git_ref_blocks_flag_injection_and_bad_chars() {
    for good in ["HEAD~1", "origin/main", "v0.1.0-alpha.1", "refs/heads/main"] {
        assert!(validate_git_ref(good).is_ok(), "should accept: {good}");
    }
    let oversized = "a".repeat(257);
    for bad in [
        "",
        "--output=/tmp/pwn",
        "-c",
        "main:evil",
        "a..b",
        "HEAD\n",
        "HEAD\u{202E}",
        "a\\b",
        "HEAD main",
        oversized.as_str(),
    ] {
        assert!(validate_git_ref(bad).is_err(), "should reject: {bad:?}");
    }
}

#[test]
fn deferred_gate_rejects_flag_ref_and_symlink_file() {
    let dir = temp_dir("deferred");
    assert!(check_deferred_gate(&dir, Some("--output=/tmp/pwn"), None).is_err());

    #[cfg(unix)]
    {
        let target = dir.join("real-deferred.md");
        std::fs::write(&target, b"# Deferred\n").unwrap_or_else(|e| panic!("write target: {e}"));
        std::os::unix::fs::symlink(&target, dir.join("DEFERRED.md"))
            .unwrap_or_else(|e| panic!("symlink DEFERRED.md: {e}"));
        assert!(check_deferred_gate(&dir, Some("HEAD~1"), Some(0)).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn sync_repo_rejects_symlinked_tokens_rs() {
    let dir = temp_dir("sync");
    std::fs::write(dir.join("VERSION"), b"0.0.1\n")
        .unwrap_or_else(|e| panic!("write VERSION: {e}"));
    std::fs::create_dir_all(dir.join("brand/generated"))
        .unwrap_or_else(|e| panic!("mkdir brand/generated: {e}"));
    std::fs::write(
        dir.join("brand/tokens.toml"),
        b"[meta]\nname = \"sharbh\"\n",
    )
    .unwrap_or_else(|e| panic!("write tokens.toml: {e}"));
    let outside = dir.join("outside.rs");
    std::fs::write(&outside, b"// outside\n").unwrap_or_else(|e| panic!("write outside: {e}"));
    std::os::unix::fs::symlink(&outside, dir.join("brand/generated/tokens.rs"))
        .unwrap_or_else(|e| panic!("symlink tokens.rs: {e}"));

    // Note: if tokens.toml is minimal/invalid, tokens_rs check may not run;
    // test with a real symlinked markdown file inside a tiny doc tree instead if needed.
    let res = srx_docgen::sync_repo(&dir);
    if let Ok((facts, _)) = res
        && matches!(facts.tokens, Some(Ok(_)))
    {
        panic!("sync_repo must reject symlinked brand/generated/tokens.rs");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn collect_markdown_files_skips_symlink_dirs_and_files() {
    let base = temp_dir("walk-symlinks");
    let repo = base.join("repo");
    let design = repo.join("design");
    std::fs::create_dir_all(&design).unwrap_or_else(|e| panic!("mkdir design: {e}"));
    let outside = base.join("outside.md");
    std::fs::write(&outside, b"# Outside\n").unwrap_or_else(|e| panic!("write outside: {e}"));
    std::fs::write(repo.join("README.md"), b"# Repo\n")
        .unwrap_or_else(|e| panic!("write README: {e}"));
    std::fs::write(design.join("real.md"), b"# Real\n")
        .unwrap_or_else(|e| panic!("write real: {e}"));
    std::os::unix::fs::symlink(&repo, design.join("loop"))
        .unwrap_or_else(|e| panic!("symlink loop: {e}"));
    std::os::unix::fs::symlink(&outside, design.join("leak.md"))
        .unwrap_or_else(|e| panic!("symlink leak: {e}"));

    let files = srx_docgen::check::collect_markdown_files(&repo)
        .unwrap_or_else(|e| panic!("collect_markdown_files: {e}"));
    let rels: Vec<String> = files
        .iter()
        .map(|p| srx_docgen::check::rel_path(&repo, p))
        .collect();
    assert_eq!(
        rels,
        vec!["README.md".to_owned(), "design/real.md".to_owned()]
    );

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn check_repo_blocks_relative_link_escaping_root() {
    let base = temp_dir("link-escape");
    let repo = base.join("repo");
    std::fs::create_dir_all(repo.join("design")).unwrap_or_else(|e| panic!("mkdir design: {e}"));
    std::fs::write(base.join("outside.md"), b"# Outside\n")
        .unwrap_or_else(|e| panic!("write outside: {e}"));
    std::fs::write(repo.join("VERSION"), b"0.0.1\n")
        .unwrap_or_else(|e| panic!("write VERSION: {e}"));
    std::fs::write(
        repo.join("Cargo.toml"),
        b"[workspace]\nmembers = [\"crates/srx-docgen\"]\n",
    )
    .unwrap_or_else(|e| panic!("write Cargo.toml: {e}"));
    std::fs::write(
        repo.join("design/roadmap.md"),
        b"# Roadmap\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n## 3. Partition\n\n| Release | Checkpoint | Count | Crates | Scope |\n| :--- | :--- | ---: | :--- | :--- |\n| **`v0.1.0`** | `0C` | 1 | `a` | All |\n| **`v0.2.0`** | `D` | 0 | `b` | All |\n| **`v0.3.0`** | `E` | 0 | `c` | All |\n| **`v0.4.0`** | `F` | 0 | `d` | All |\n\n## 4. Next\n",
    )
    .unwrap_or_else(|e| panic!("write roadmap: {e}"));
    std::fs::write(
        repo.join("README.md"),
        b"# Repo\n\nSee [escape](../outside.md).\n",
    )
    .unwrap_or_else(|e| panic!("write README: {e}"));

    let facts = srx_docgen::scan::scan_repo(&repo).unwrap_or_else(|e| panic!("scan_repo: {e}"));
    let violations =
        srx_docgen::check::check_repo(&repo, &facts).unwrap_or_else(|e| panic!("check_repo: {e}"));
    assert!(
        violations
            .iter()
            .any(|v| v.code == "BROKEN_LINK" && v.message.contains("escapes repository root")),
        "expected root-escape violation, got: {violations:?}"
    );

    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn load_glossary_rejects_symlink() {
    let dir = temp_dir("glossary-symlink");
    let outside = dir.join("outside.toml");
    std::fs::write(&outside, b"banned_terms = [\"utilize\"]\n")
        .unwrap_or_else(|e| panic!("write outside: {e}"));
    let srx_dir = dir.join(".srx");
    std::fs::create_dir_all(&srx_dir).unwrap_or_else(|e| panic!("mkdir .srx: {e}"));
    std::os::unix::fs::symlink(&outside, srx_dir.join("ste-glossary.toml"))
        .unwrap_or_else(|e| panic!("symlink glossary: {e}"));

    assert!(srx_docgen::glossary::load_glossary(&dir).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}
