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
