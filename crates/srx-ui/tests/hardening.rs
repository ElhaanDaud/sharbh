#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_kit::UiStateStore;
use srx_ui::security::MAX_DROPPED_PATH_BYTES;
use srx_ui::workspace::{MAX_WORKSPACE_PATH_BYTES, is_sensitive_search_path};
use srx_ui::{
    DeepLinkGuard, DropPasteGuard, is_protected_write_path, load_or_rotate_ui_state_file,
    resolve_confined_path, save_ui_state_file,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-ui-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn protected_write_paths_block_case_variants_backslashes_traversal_and_githooks() {
    for path in [
        "CARGO.TOML",
        "././Cargo.toml",
        "DENY.TOML",
        ".SRX/config.toml",
        ".srx\\config.toml",
        ".GitHub/Workflows/ci.yml",
        ".githooks/pre-commit",
        "sub/../notes.txt",
        ".git/HEAD",
    ] {
        assert!(
            is_protected_write_path(path),
            "expected protected path: {path}"
        );
    }
    assert!(!is_protected_write_path("src/lib.rs"));
}

#[test]
fn sensitive_search_and_confined_paths_block_credentials_bidi_and_oversized() {
    let dir = temp_dir("confined");
    std::fs::create_dir_all(dir.join(".ssh")).unwrap_or_else(|e| panic!("mkdir .ssh: {e}"));
    std::fs::write(dir.join(".ssh/id_rsa"), "secret").unwrap_or_else(|e| panic!("id_rsa: {e}"));
    std::fs::write(dir.join("master.key"), "secret").unwrap_or_else(|e| panic!("master.key: {e}"));
    std::fs::write(dir.join("cert.p8"), "secret").unwrap_or_else(|e| panic!("cert.p8: {e}"));
    std::fs::write(dir.join("notes.txt"), "hello").unwrap_or_else(|e| panic!("notes: {e}"));

    for path in [
        ".ssh/id_rsa",
        ".aws/credentials",
        "cert.pem",
        "key.p8",
        "token.jwk",
        "master.key",
        "secrets.yaml",
        ".pgpass",
        ".mcp.json",
    ] {
        assert!(
            is_sensitive_search_path(path),
            "expected sensitive search path: {path}"
        );
    }

    assert!(resolve_confined_path(&dir, ".ssh/id_rsa").is_err());
    assert!(resolve_confined_path(&dir, "master.key").is_err());
    assert!(resolve_confined_path(&dir, "cert.p8").is_err());
    assert!(resolve_confined_path(&dir, "note\u{202E}txt").is_err());
    assert!(resolve_confined_path(&dir, &"a".repeat(MAX_WORKSPACE_PATH_BYTES + 1)).is_err());

    #[cfg(unix)]
    {
        let link = dir.join("sym.txt");
        std::os::unix::fs::symlink(dir.join("notes.txt"), &link)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(resolve_confined_path(&dir, "sym.txt").is_err());
    }

    assert!(resolve_confined_path(&dir, "notes.txt").is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deep_link_and_drop_paste_guards_reject_c1_bidi_sensitive_and_oversized() {
    let mut dl = DeepLinkGuard::new();
    assert!(
        dl.validate("sharbh://v1/open-workspace?a=\u{0085}", 1_000)
            .is_err()
    );
    assert!(
        dl.validate("sharbh://v1/open-workspace?a=\u{202E}", 2_000)
            .is_err()
    );
    assert!(
        dl.validate("sharbh://v1/open-workspace?ok=1", 3_000)
            .is_ok()
    );

    let dp = DropPasteGuard::new();
    assert!(dp.validate_path("notes\u{0085}.txt").is_err());
    assert!(dp.validate_path("notes\u{202E}.txt").is_err());
    assert!(dp.validate_path("id_rsa").is_err());
    assert!(dp.validate_path("cert.pem").is_err());
    assert!(dp.validate_path("master.key").is_err());
    assert!(
        dp.validate_path(&"a".repeat(MAX_DROPPED_PATH_BYTES + 1))
            .is_err()
    );
    assert!(dp.validate_path("docs/notes.txt").is_ok());
}

#[test]
fn ui_state_save_sets_0600_and_load_rejects_symlinks() {
    let dir = temp_dir("state");
    let state_path = dir.join("ui-state.v1.json");
    let state = UiStateStore {
        repo_root_hash: [7u8; 32],
        ..UiStateStore::default()
    };
    save_ui_state_file(&state_path, &state).unwrap_or_else(|e| panic!("save state: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta =
            std::fs::symlink_metadata(&state_path).unwrap_or_else(|e| panic!("stat state: {e}"));
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);

        let sym = dir.join("sym-state.json");
        std::os::unix::fs::symlink(&state_path, &sym)
            .unwrap_or_else(|e| panic!("symlink state: {e}"));
        assert!(load_or_rotate_ui_state_file(&sym, [7u8; 32]).is_err());
    }

    let loaded = load_or_rotate_ui_state_file(&state_path, [7u8; 32])
        .unwrap_or_else(|e| panic!("load state: {e}"));
    assert!(!loaded.rotated_corrupt);
    assert_eq!(loaded.state.repo_root_hash, [7u8; 32]);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn media_rejects_bidi_query_fragment_and_plus_range() {
    use srx_ui::{MediaStreamRegistry, parse_range_header};

    let mut reg = MediaStreamRegistry::new([3u8; 32]);
    for bad_path in [
        "img/a?token=1.png",
        "img/a#frag.png",
        "img/a\u{202E}png",
        "img/a\u{0085}.png",
    ] {
        assert!(
            reg.issue_token(bad_path, "image/png", 100, 999).is_err(),
            "expected media path reject for {bad_path:?}"
        );
    }
    assert!(reg.issue_token("img/ok.png", "image/png", 100, 999).is_ok());

    assert!(parse_range_header("bytes=+0-10", 100).is_err());
    assert!(parse_range_header("bytes=0-+10", 100).is_err());
    assert!(parse_range_header("bytes=-+10", 100).is_err());
    assert!(parse_range_header("bytes=0-10", 100).is_ok());
}

#[test]
fn preview_url_guard_blocks_c1_and_bidi_controls() {
    use srx_ui::PreviewUrlGuard;

    let guard = PreviewUrlGuard::new();
    assert!(guard.validate("http://feat-abc123.localhost:3000/").is_ok());
    assert!(
        guard
            .validate("http://feat-abc123.localhost:3000/\u{0085}")
            .is_err()
    );
    assert!(
        guard
            .validate("http://feat-abc123.localhost:3000/\u{202E}")
            .is_err()
    );
}

#[test]
fn ui_cli_rejects_control_and_bidi_paths() {
    let bin = env!("CARGO_BIN_EXE_srx-ui");
    for bad in ["/tmp/a\u{202E}b", "/tmp/a\u{0085}b", ""] {
        let out = std::process::Command::new(bin)
            .args(["--smoke-render", "--state-dir", bad])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx-ui: {e}"));
        assert!(
            !out.status.success(),
            "expected srx-ui to reject --state-dir={bad:?}"
        );
    }
}
