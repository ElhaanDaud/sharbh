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

#[test]
fn deep_design_sourcemap_scrub_overlay_editor_and_ipc_hardening() {
    use srx_design::{
        BoxRect, BoxSpacing, DesignError, DesignModeSession, DesignOverlayState,
        DesignWebviewTransport, MAX_ALIGNMENT_SIBLINGS, MAX_EDITOR_OPEN_BYTES,
        MAX_LINE_PREVIEW_BYTES, MAX_SNAPSHOT_ELEMENTS, MAX_SOURCE_MAP_LINES, MAX_SOURCE_PATH_BYTES,
        OverlayMode, SourceMapV3, SourceNavigationTarget, open_source_in_editor,
    };
    use srx_webview::{BrowserProfileId, WebviewIpcRequest, WebviewIpcResponse};

    // 1. SourceMapV3 line amplification & oversized sourceRoot/names rejected.
    let many_lines = format!(
        r#"{{"version":3,"sources":[],"names":[],"mappings":"{}"}}"#,
        ";".repeat(MAX_SOURCE_MAP_LINES)
    );
    assert!(matches!(
        SourceMapV3::parse_bytes(many_lines.as_bytes()),
        Err(DesignError::InvalidSourceMap(_))
    ));
    let big_root = format!(
        r#"{{"version":3,"sourceRoot":"{}","sources":[],"names":[],"mappings":""}}"#,
        "a".repeat(MAX_SOURCE_PATH_BYTES + 1)
    );
    assert!(matches!(
        SourceMapV3::parse_bytes(big_root.as_bytes()),
        Err(DesignError::InvalidSourceMap(_))
    ));
    let big_name = format!(
        r#"{{"version":3,"sources":[],"names":["{}"],"mappings":""}}"#,
        "n".repeat(MAX_SOURCE_PATH_BYTES + 1)
    );
    assert!(matches!(
        SourceMapV3::parse_bytes(big_name.as_bytes()),
        Err(DesignError::InvalidSourceMap(_))
    ));

    // 2. WorkspaceSourceResolver rejects invisible chars, trailing dot/space, .kube, .docker, and combined depth.
    let ws = temp_dir("deep-sm");
    let kube_dir = ws.join(".kube");
    let docker_dir = ws.join(".docker");
    fs::create_dir_all(&kube_dir).unwrap_or_else(|e| panic!("mkdir .kube: {e}"));
    fs::create_dir_all(&docker_dir).unwrap_or_else(|e| panic!("mkdir .docker: {e}"));
    fs::write(kube_dir.join("config"), b"clusters: []\n")
        .unwrap_or_else(|e| panic!("write .kube/config: {e}"));
    fs::write(docker_dir.join("config.json"), b"{}\n")
        .unwrap_or_else(|e| panic!("write .docker/config.json: {e}"));

    let resolver =
        WorkspaceSourceResolver::new(&ws).unwrap_or_else(|e| panic!("new resolver: {e}"));
    for blocked in [
        "src/\u{200B}app.rs",
        ".env.",
        "src/con .rs",
        ".kube/config",
        ".docker/config.json",
    ] {
        assert!(
            matches!(
                resolver.resolve_source_path(None, blocked),
                Err(DesignError::WorkspaceEscape(_))
            ),
            "expected WorkspaceEscape for {blocked:?}"
        );
    }
    let root_40 = std::iter::repeat_n("a", 40).collect::<Vec<_>>().join("/");
    let src_30 = std::iter::repeat_n("b", 30).collect::<Vec<_>>().join("/");
    assert!(matches!(
        resolver.resolve_source_path(Some(&root_40), &src_30),
        Err(DesignError::WorkspaceEscape(_))
    ));

    // 3. scrub_dom_inspection defeats ZWSP-split secrets, trailing-dot JWT, new headers/keys, 2-byte ESC, and sensitive attr/input_type.
    let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyIn0.sig1234567890abcdef";
    let mut attrs = BTreeMap::new();
    attrs.insert("  pa\u{200B}ssword ".to_owned(), "hunter2".to_owned());
    let mut computed = BTreeMap::new();
    computed.insert("--s".to_owned(), "none".to_owned());
    let mut proposed = BTreeMap::new();
    proposed.insert(
        "--s".to_owned(),
        format!(
            "Bea\u{200B}rer zwsp_tok to\u{200B}ken=kv_tok ey\u{200B}J{} \nX-Csrf-Token: csrf_val\nrefresh_token=rt_val",
            &jwt[3..]
        ),
    );
    let mut computed_dot = computed;
    computed_dot.insert("--j".to_owned(), "none".to_owned());
    proposed.insert("--j".to_owned(), format!("{jwt}."));

    let raw = RawDomInspection {
        element_ref: ElementRef {
            handle: "@e1".to_owned(),
            frame_epoch: 1,
            role: "textbox".to_owned(),
            accessible_name: "Secret".to_owned(),
        },
        tag_name: "input".to_owned(),
        input_type: Some("  hid\u{200B}den ".to_owned()),
        css_selector: "div\x1b(B.clean\u{200B}".to_owned(),
        attributes: attrs,
        computed_styles: computed_dot,
        proposed_styles: proposed,
        text_excerpt: Some("hidden-text".to_owned()),
        raw_html: None,
        cookies: None,
        auth_headers: None,
        source_hint: None,
    };
    let secret_src = SourceNavigationTarget {
        relative_path: PathBuf::from(format!("src/Bearer zwsp_path_tok/{}", "x".repeat(1200))),
        canonical_path: ws.join("unused.rs"),
        line: 0,
        column: 0,
        symbol_name: None,
    };
    let sanitized = scrub_dom_inspection(&raw, Some(&secret_src));
    assert_eq!(sanitized.css_selector, "div.clean");
    // 1 hidden input_type excerpt + 1 sensitive attr + secrets in --s, --j, relative_path.
    assert!(sanitized.redaction_count >= 5);
    let json = serde_json::to_string(&sanitized).unwrap_or_else(|e| panic!("json: {e}"));
    for leaked in [
        "zwsp_tok",
        "kv_tok",
        "csrf_val",
        "rt_val",
        "sig1234567890abcdef",
        "zwsp_path_tok",
    ] {
        assert!(!json.contains(leaked), "leaked {leaked:?} in {json}");
    }
    let src_loc = sanitized
        .source_location
        .unwrap_or_else(|| panic!("expected source_location"));
    assert!(src_loc.relative_path.len() <= MAX_SOURCE_PATH_BYTES);
    assert!(
        sanitized
            .css_token_diffs
            .iter()
            .find(|d| d.property == "--j")
            .is_some_and(|d| d.after == "[REDACTED:SRX]."),
        "expected trailing dot preserved after JWT redaction"
    );

    // 4. DesignOverlayState rejects BoxRect/BoxSpacing overflow, DimensionReadout overflow, and excessive siblings.
    let mut overlay = DesignOverlayState::new();
    let _ = overlay.toggle_mode(OverlayMode::Alignment);
    let _ = overlay.toggle_mode(OverlayMode::Dimensions);
    let huge_rect = BoxRect {
        x: f64::MAX,
        y: 0.0,
        width: f64::MAX,
        height: 1.0,
    };
    assert!(huge_rect.validate().is_err());
    let huge_spacing = BoxSpacing {
        top: f64::MAX,
        right: 0.0,
        bottom: f64::MAX,
        left: 0.0,
    };
    assert!(huge_spacing.validate().is_err());
    let huge_horiz_spacing = BoxSpacing {
        top: 0.0,
        right: f64::MAX,
        bottom: 0.0,
        left: f64::MAX,
    };
    assert!(huge_horiz_spacing.validate().is_err());
    let half_max_rect = BoxRect {
        x: 0.0,
        y: 0.0,
        width: f64::MAX / 2.0,
        height: 10.0,
    };
    let half_max_pad = BoxSpacing {
        top: 0.0,
        right: f64::MAX / 2.0,
        bottom: 0.0,
        left: f64::MAX / 2.0,
    };
    let zero_margin = BoxSpacing {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };
    assert!(
        overlay
            .compute_dimension_readout(&half_max_rect, &half_max_pad, &zero_margin)
            .is_err()
    );
    let ok_rect = BoxRect {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let too_many_sibs = vec![ok_rect; MAX_ALIGNMENT_SIBLINGS + 1];
    assert!(
        overlay
            .compute_alignment_guides(&ok_rect, &too_many_sibs, 1.0)
            .is_err()
    );

    // 5. open_source_in_editor rejects sensitive relative_path and caps long line_preview while keeping exact column_char.
    let env_file = ws.join(".env");
    fs::write(&env_file, b"SECRET=1\n").unwrap_or_else(|e| panic!("write .env: {e}"));
    let env_target = SourceNavigationTarget {
        relative_path: PathBuf::from(".env"),
        canonical_path: env_file,
        line: 0,
        column: 0,
        symbol_name: None,
    };
    assert!(matches!(
        open_source_in_editor(&env_target, MAX_EDITOR_OPEN_BYTES),
        Err(DesignError::WorkspaceEscape(_))
    ));

    let minified_file = ws.join("bundle.js");
    fs::write(&minified_file, "a".repeat(10_000)).unwrap_or_else(|e| panic!("write min: {e}"));
    let min_target = SourceNavigationTarget {
        relative_path: PathBuf::from("bundle.js"),
        canonical_path: minified_file,
        line: 0,
        column: 6_000,
        symbol_name: None,
    };
    let (_buf, nav) = open_source_in_editor(&min_target, MAX_EDITOR_OPEN_BYTES)
        .unwrap_or_else(|e| panic!("open minified: {e}"));
    assert_eq!(nav.column_char, 6_000);
    assert_eq!(nav.line_preview.len(), MAX_LINE_PREVIEW_BYTES);

    // 6. snapshot_elements sanitizes ANSI/invisible errors and rejects > MAX_SNAPSHOT_ELEMENTS.
    struct ErrTransport;
    impl DesignWebviewTransport for ErrTransport {
        fn send(&self, _req: &WebviewIpcRequest) -> Result<WebviewIpcResponse, DesignError> {
            Ok(WebviewIpcResponse {
                ok: false,
                payload: None,
                error: Some("\x1b[31mbad\u{200B}ipc\u{202E}err".to_owned()),
            })
        }
    }
    struct FloodTransport;
    impl DesignWebviewTransport for FloodTransport {
        fn send(&self, _req: &WebviewIpcRequest) -> Result<WebviewIpcResponse, DesignError> {
            let elems: Vec<ElementRef> = (0..=MAX_SNAPSHOT_ELEMENTS)
                .map(|i| ElementRef {
                    handle: format!("@e{i}"),
                    frame_epoch: 1,
                    role: "button".to_owned(),
                    accessible_name: "x".to_owned(),
                })
                .collect();
            Ok(WebviewIpcResponse {
                ok: true,
                payload: Some(
                    serde_json::to_value(elems).unwrap_or_else(|e| panic!("to_value: {e}")),
                ),
                error: None,
            })
        }
    }
    let session = DesignModeSession::new(resolver);
    let profile = BrowserProfileId::parse("harden").unwrap_or_else(|e| panic!("profile: {e}"));
    match session.snapshot_elements(&ErrTransport, &profile, 10) {
        Err(DesignError::WebviewIpc(msg)) => {
            assert!(!msg.contains('\x1b'));
            assert!(!msg.contains('\u{200B}'));
            assert!(!msg.contains('\u{202E}'));
            assert_eq!(msg, "badipcerr");
        }
        other => panic!("expected sanitized WebviewIpc error, got {other:?}"),
    }
    assert!(matches!(
        session.snapshot_elements(&FloodTransport, &profile, 10),
        Err(DesignError::WebviewIpc(_))
    ));

    let _ = fs::remove_dir_all(&ws);
}
