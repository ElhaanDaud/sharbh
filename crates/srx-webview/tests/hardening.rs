#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening integration tests for `srx-webview` IPC, PDF, SSRF, vault, and profile guards.

use srx_proto::EgressTier;
use srx_sandbox::{LoopbackPreviewProxy, PreviewProxy, PreviewRoute};
use srx_webview::{
    BrowserProfileId, FrameContext, FrameElementSpec, HumanGestureToken, IsolatedWebviewEngine,
    LinkPreviewRequest, MAX_GESTURE_TTL_MS, MAX_IPC_FRAME_BYTES, ProfileStorageLayout,
    TrustedChromeVault, VaultOrigin, WebviewAction, WebviewError, WebviewPolicy,
    extract_url_origin, is_loopback_host_or_ip, render_pdf_visual_preview,
    sanitize_link_preview_card, validate_link_preview_request,
};
use std::fs;
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn pdf_rejects_hex_escaped_and_expanded_active_actions_without_false_positives() {
    let bad_pdfs: [&[u8]; 9] = [
        b"%PDF-1.7\n/#4aavaScript (alert(1))",
        b"%PDF-1.7\n/J#53 (alert(1))",
        b"%PDF-1.7\n/Open#41ction << >>",
        b"%PDF-1.7\n/#41A << >>",
        b"%PDF-1.7\n/RichMedia << >>",
        b"%PDF-1.7\n/XFA << >>",
        b"%PDF-1.7\n/GoToR << >>",
        b"%PDF-1.7\n/SubmitForm << >>",
        b"%PDF-1.7\n/ImportData << >>",
    ];
    for pdf in bad_pdfs {
        assert!(
            matches!(
                render_pdf_visual_preview(pdf, 0, 64, 64),
                Err(WebviewError::PdfRejected(_))
            ),
            "expected PdfRejected for {:?}",
            String::from_utf8_lossy(pdf)
        );
    }

    let benign =
        b"%PDF-1.7\n1 0 obj << /Type /Catalog /Format /JSON /Tag /AAA >> endobj\n2 0 obj << /Type /Page >> endobj\n(Safe text)\n";
    let ok = render_pdf_visual_preview(benign, 0, 64, 64)
        .unwrap_or_else(|e| panic!("benign pdf rejected: {e}"));
    assert_eq!(ok.page_count, 1);
}

#[test]
fn preview_blocks_ipv4_mapped_v6_trailing_dot_localhost_backslashes_and_invalid_ports() {
    assert!(is_loopback_host_or_ip("localhost."));
    assert!(is_loopback_host_or_ip("::ffff:127.0.0.1"));
    assert!(is_loopback_host_or_ip("::ffff:0.0.0.0"));

    for bad_url in [
        "https://example.org\\path",
        "https://example.org/a b",
        "https://example.org/\x07bad",
        "https://example.org:abc/",
        "https://example.org:0/",
        "https://[::1]:0/",
        "https://example.org:80:90/",
    ] {
        assert!(
            matches!(
                extract_url_origin(bad_url),
                Err(WebviewError::SsrfDenied { .. })
            ),
            "expected SsrfDenied for {bad_url}"
        );
    }

    for loopback_url in ["http://foo.localhost./", "http://[::ffff:127.0.0.1]:8080/"] {
        let req = LinkPreviewRequest {
            url: loopback_url.to_owned(),
            resolved_ips: Vec::new(),
            egress_tier: EgressTier::InternetRelay,
            allow_lan_rfc1918: false,
            redirect_hops: Vec::new(),
        };
        assert!(
            matches!(
                validate_link_preview_request(&req, None, 1_000),
                Err(WebviewError::PreviewProxyRequired(_))
            ),
            "expected PreviewProxyRequired for {loopback_url}"
        );
    }

    let card = sanitize_link_preview_card("https://example.org/\x1b[31m", "Title", "Desc");
    assert!(!card.url.contains('\x1b'));
}

#[test]
fn vault_and_profile_enforce_origin_ports_zero_gesture_ttl_pruning_and_action_guards() {
    for bad_origin in [
        "https://example.org:abc",
        "https://example.org:0",
        "https://example.org\\foo",
        "https://example.org\x07",
    ] {
        assert!(
            matches!(
                VaultOrigin::parse(bad_origin),
                Err(WebviewError::InvalidVaultOrigin(_))
            ),
            "expected InvalidVaultOrigin for {bad_origin}"
        );
    }

    let prof = BrowserProfileId::parse("hardening").unwrap_or_else(|e| panic!("prof: {e}"));
    let origin =
        VaultOrigin::parse("https://vault.example.org").unwrap_or_else(|e| panic!("origin: {e}"));
    let mut vault = TrustedChromeVault::new();
    assert!(matches!(
        vault.store_credential(prof.clone(), origin.clone(), "u".to_owned(), String::new()),
        Err(WebviewError::Storage(_))
    ));
    vault
        .store_credential(
            prof.clone(),
            origin.clone(),
            "alice".to_owned(),
            "s3cret".to_owned(),
        )
        .unwrap_or_else(|e| panic!("store: {e}"));

    assert!(matches!(
        vault.autofill_for_trusted_chrome(
            &prof,
            &origin,
            &origin,
            FrameContext::TopFrame,
            HumanGestureToken::new(0, 100),
            200,
        ),
        Err(WebviewError::HumanGestureRequired)
    ));
    let _lease = vault
        .autofill_for_trusted_chrome(
            &prof,
            &origin,
            &origin,
            FrameContext::TopFrame,
            HumanGestureToken::new(42, 1_000),
            1_100,
        )
        .unwrap_or_else(|e| panic!("first autofill: {e}"));
    assert!(matches!(
        vault.autofill_for_trusted_chrome(
            &prof,
            &origin,
            &origin,
            FrameContext::TopFrame,
            HumanGestureToken::new(42, 1_000),
            1_200,
        ),
        Err(WebviewError::HumanGestureRequired)
    ));
    // After expiry, gesture id 42 is pruned on the next valid autofill call.
    let after_expiry = 1_000 + MAX_GESTURE_TTL_MS + 100;
    let _lease2 = vault
        .autofill_for_trusted_chrome(
            &prof,
            &origin,
            &origin,
            FrameContext::TopFrame,
            HumanGestureToken::new(42, after_expiry),
            after_expiry + 10,
        )
        .unwrap_or_else(|e| panic!("post-expiry autofill: {e}"));

    let now_ns = 1_000_000_000i64;
    let proxy = Arc::new(LoopbackPreviewProxy::new());
    let host = LoopbackPreviewProxy::format_loopback_host("main", "wt-h");
    proxy
        .register_route(
            &PreviewRoute {
                branch_slug: "main".to_owned(),
                worktree_id: "wt-h".to_owned(),
                leased_port: 4173,
                loopback_host: host.clone(),
                expires_ns: now_ns + 60_000_000_000,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("register route: {e}"));
    let engine = IsolatedWebviewEngine::new(Some(proxy), EgressTier::AirgapLocal, false);
    engine
        .open_profile_sync(WebviewPolicy {
            profile: prof.clone(),
            user_agent_override: None,
            allow_downloads: false,
            preview_proxy_only: true,
        })
        .unwrap_or_else(|e| panic!("open: {e}"));
    let _ = engine
        .navigate(
            &prof,
            &format!("http://{host}/"),
            &[],
            &[FrameElementSpec {
                role: "button".to_owned(),
                accessible_name: "Go".to_owned(),
            }],
            now_ns,
        )
        .unwrap_or_else(|e| panic!("nav: {e}"));
    let target = engine
        .snapshot_refs_sync(&prof, 64)
        .unwrap_or_else(|e| panic!("snap: {e}"))
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing @e1"));

    let bad_upload = serde_json::to_string(&WebviewAction::FileUpload {
        file_name: "../secret".to_owned(),
        target_origin: format!("http://{host}"),
        user_approved: true,
    })
    .unwrap_or_else(|e| panic!("ser upload: {e}"));
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, &bad_upload),
        Err(WebviewError::Ipc(_))
    ));

    for bad_nav in ["http://127.0.0.1:4173/", "https://evil.example/"] {
        let nav_json = serde_json::to_string(&WebviewAction::Navigate {
            url: bad_nav.to_owned(),
        })
        .unwrap_or_else(|e| panic!("ser nav: {e}"));
        assert!(
            matches!(
                engine.invoke_ref_sync(&prof, &target, &nav_json),
                Err(WebviewError::PreviewProxyRequired(_))
            ),
            "expected PreviewProxyRequired for {bad_nav}"
        );
    }

    let huge_json = format!(
        "{{\"kind\":\"TypeText\",\"text\":\"{}\"}}",
        "a".repeat(MAX_IPC_FRAME_BYTES)
    );
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, &huge_json),
        Err(WebviewError::Ipc(_))
    ));

    let file_path = std::env::temp_dir().join(format!("srx-wv-file-{}", Uuid::now_v7()));
    fs::write(&file_path, b"not-a-dir").unwrap_or_else(|e| panic!("write file: {e}"));
    assert!(matches!(
        ProfileStorageLayout::ensure(&file_path, &prof),
        Err(WebviewError::Storage(_))
    ));
    let _ = fs::remove_file(&file_path);
}

#[cfg(unix)]
#[test]
fn uds_ipc_rejects_oversized_frame_and_non_socket_client_target() {
    use srx_webview::{WebviewIpcClient, WebviewIpcRequest, WebviewIpcServer};
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let sock_path = std::env::temp_dir().join(format!("srx-wv-big-{}.sock", Uuid::now_v7()));
    let server = WebviewIpcServer::bind(&sock_path).unwrap_or_else(|e| panic!("bind: {e}"));
    let sock_clone = sock_path.clone();
    let handle = std::thread::spawn(move || {
        let engine = IsolatedWebviewEngine::default();
        server.serve_one(&engine)
    });

    let mut client = UnixStream::connect(&sock_clone).unwrap_or_else(|e| panic!("connect: {e}"));
    let oversized = vec![b'a'; MAX_IPC_FRAME_BYTES + 64];
    let _ = client.write_all(&oversized);
    let _ = client.flush();
    drop(client);

    let joined = handle
        .join()
        .unwrap_or_else(|_| panic!("server thread panicked"));
    assert!(matches!(joined, Err(WebviewError::Ipc(_))));

    let reg_file = std::env::temp_dir().join(format!("srx-wv-reg-{}", Uuid::now_v7()));
    fs::write(&reg_file, b"regular-file").unwrap_or_else(|e| panic!("write reg: {e}"));
    assert!(matches!(
        WebviewIpcClient::send(&reg_file, &WebviewIpcRequest::Ping),
        Err(WebviewError::Ipc(_))
    ));
    let _ = fs::remove_file(&reg_file);
}
