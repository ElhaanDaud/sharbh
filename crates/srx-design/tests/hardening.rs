#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening regression tests for `srx-design` (`FF-098`).

use srx_design::{RawDomInspection, WorkspaceSourceResolver, scrub_dom_inspection};
use srx_webview::ElementRef;
use std::collections::BTreeMap;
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
        "srx-design-harden-{label}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn sourcemap_resolver_blocks_sensitive_paths_percent_and_reserved_names() {
    let ws = temp_dir("sourcemap");
    let src_dir = ws.join("src");
    let git_dir = ws.join(".git");
    let cert_dir = ws.join("certs");
    fs::create_dir_all(&src_dir).unwrap_or_else(|e| panic!("mkdir src: {e}"));
    fs::create_dir_all(&git_dir).unwrap_or_else(|e| panic!("mkdir .git: {e}"));
    fs::create_dir_all(&cert_dir).unwrap_or_else(|e| panic!("mkdir certs: {e}"));

    fs::write(ws.join(".env"), b"API_KEY=secret\n").unwrap_or_else(|e| panic!("write .env: {e}"));
    fs::write(git_dir.join("config"), b"[core]\n")
        .unwrap_or_else(|e| panic!("write .git/config: {e}"));
    fs::write(cert_dir.join("server.pem"), b"-----BEGIN-----\n")
        .unwrap_or_else(|e| panic!("write pem: {e}"));
    fs::write(src_dir.join("app.rs"), b"fn main() {}\n")
        .unwrap_or_else(|e| panic!("write app.rs: {e}"));

    let resolver =
        WorkspaceSourceResolver::new(&ws).unwrap_or_else(|e| panic!("new resolver: {e}"));

    for blocked in [
        ".env",
        ".git/config",
        "certs/server.pem",
        "src/%2e%2e/app.rs",
        "src/con.rs",
    ] {
        assert!(
            resolver.resolve_source_path(None, blocked).is_err(),
            "expected resolver to reject {blocked}"
        );
    }

    assert!(resolver.resolve_source_path(None, "src/app.rs").is_ok());
    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn scrub_dom_inspection_strips_dcs_apc_c1_and_defeats_escape_split_secrets() {
    let mut computed = BTreeMap::new();
    let mut proposed = BTreeMap::new();
    computed.insert("color".to_owned(), "red".to_owned());
    proposed.insert(
        "color".to_owned(),
        "Bea\u{202E}rer topsecret123\nAuthorization: Token tok_abc123\nX-Api-Key: secret_key_42"
            .to_owned(),
    );

    let raw = RawDomInspection {
        element_ref: ElementRef {
            handle: "@e1".to_owned(),
            frame_epoch: 1,
            role: "button".to_owned(),
            accessible_name: "Save".to_owned(),
        },
        tag_name: "button".to_owned(),
        input_type: None,
        css_selector: "div\x1bP1+q544e\x1b\\\x1b_Gsecret\x1b\\\u{009B}31m.btn".to_owned(),
        attributes: BTreeMap::new(),
        computed_styles: computed,
        proposed_styles: proposed,
        text_excerpt: None,
        raw_html: None,
        cookies: None,
        auth_headers: None,
        source_hint: None,
    };

    let sanitized = scrub_dom_inspection(&raw, None);
    assert_eq!(sanitized.css_selector, "div.btn");
    assert!(sanitized.redaction_count > 0);

    let after = sanitized
        .css_token_diffs
        .first()
        .map(|d| d.after.as_str())
        .unwrap_or("");
    assert!(
        after.contains("[REDACTED:SRX]"),
        "expected redaction marker in: {after}"
    );
    for leaked in ["topsecret123", "tok_abc123", "secret_key_42", "544e", "31m"] {
        assert!(
            !after.contains(leaked) && !sanitized.css_selector.contains(leaked),
            "leaked substring {leaked:?} in sanitized payload"
        );
    }
}

#[cfg(unix)]
#[test]
fn open_source_in_editor_rejects_symlink_target() {
    use srx_design::{
        DesignError, MAX_EDITOR_OPEN_BYTES, SourceNavigationTarget, open_source_in_editor,
    };
    use std::os::unix::fs::symlink;

    let ws = temp_dir("editor-sym");
    let real = ws.join("real.rs");
    let link = ws.join("link.rs");
    fs::write(&real, b"fn ok() {}\n").unwrap_or_else(|e| panic!("write real.rs: {e}"));
    symlink(&real, &link).unwrap_or_else(|e| panic!("symlink link.rs: {e}"));

    let target = SourceNavigationTarget {
        relative_path: PathBuf::from("link.rs"),
        canonical_path: link,
        line: 0,
        column: 0,
        symbol_name: None,
    };
    let res = open_source_in_editor(&target, MAX_EDITOR_OPEN_BYTES);
    assert!(matches!(res, Err(DesignError::SymlinkRejected(_))));

    let _ = fs::remove_dir_all(&ws);
}
