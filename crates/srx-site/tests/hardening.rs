#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_site::cli::{validate_base_path, validate_origin};
use srx_site::validate_build_out_dir;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-site-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn validate_origin_and_base_path_block_injection() {
    assert!(validate_origin("https://sharbh.dev").is_ok());
    assert!(validate_origin("https://sharbhdev.github.io").is_ok());
    for bad in [
        "",
        "javascript:alert(1)",
        "https://",
        "https://sharbh.dev/evil\n",
        "https://sharbh.dev\u{202E}",
        "https://user@sharbh.dev",
        "https://sharbh.dev\\x",
        "https://sharbh.dev/path",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_base_path("/").is_ok());
    assert!(validate_base_path("/sharbh").is_ok());
    for bad in [
        "",
        "no-leading-slash",
        "/../escape",
        "/sharbh\\x",
        "/sharbh\u{202E}",
        "/a?b",
        "/a#b",
    ] {
        assert!(
            validate_base_path(bad).is_err(),
            "base_path must reject: {bad:?}"
        );
    }
}

#[test]
fn build_site_refuses_root_repo_bidi_and_symlink_out_dir() {
    let dir = temp_dir("outdir");
    assert!(validate_build_out_dir(&dir, Path::new("")).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/")).is_err());
    assert!(validate_build_out_dir(&dir, &dir).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/tmp/out\u{202E}dir")).is_err());

    #[cfg(unix)]
    {
        use srx_site::build_site;
        use srx_site::cli::{BuildMode, BuildOptions, SiteTarget};
        let victim = dir.join("victim");
        let sentinel = victim.join("keep.txt");
        std::fs::create_dir_all(&victim).unwrap_or_else(|e| panic!("mkdir victim: {e}"));
        std::fs::write(&sentinel, b"precious").unwrap_or_else(|e| panic!("write sentinel: {e}"));
        let sym_out = dir.join("sym-out");
        std::os::unix::fs::symlink(&victim, &sym_out)
            .unwrap_or_else(|e| panic!("symlink out: {e}"));

        let opts = BuildOptions {
            target: SiteTarget::Website,
            repo: dir.clone(),
            out: sym_out,
            origin: "https://sharbh.dev".to_owned(),
            base_path: "/".to_owned(),
            mode: BuildMode::Slim,
            release_manifest: None,
            arcade_dir: None,
        };
        assert!(build_site(&opts).is_err());
        assert!(sentinel.is_file(), "symlink target must not be deleted");
    }

    let _ = std::fs::remove_dir_all(&dir);
}
