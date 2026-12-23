#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening integration tests for `srx-webview` IPC, PDF, SSRF, vault, and profile guards.

use srx_proto::EgressTier;
use srx_sandbox::{LoopbackPreviewProxy, PreviewProxy, PreviewRoute};
use srx_webview::{
    BrowserProfileId, FrameContext, FrameElementSpec, HumanGestureToken, IpcElementSeed,
    IsolatedWebviewEngine, LinkPreviewRequest, MAX_GESTURE_TTL_MS, MAX_IPC_FRAME_BYTES,
    MAX_RESOLVED_IPS, MAX_SNAPSHOT_REFS, MAX_VAULT_CREDENTIAL_BYTES, ProfileStorageLayout,
    TrustedChromeVault, VaultOrigin, WebviewAction, WebviewError, WebviewIpcRequest, WebviewPolicy,
    dispatch_ipc_request, extract_url_origin, is_loopback_host_or_ip, render_pdf_visual_preview,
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

#[test]
fn ssrf_action_pdf_vault_and_ipc_deep_hardening() {
    use std::net::{IpAddr, Ipv4Addr};

    // 1. URL origin rejects BiDi, Unicode whitespace, malformed IPv6, zone IDs, and non-canonical IPv4.
    for bad_url in [
        "https://example.org/\u{202E}evil",
        "https://example.org/\u{00A0}space",
        "https://[not-an-ip]/",
        "https://[::1%25lo0]/",
        "https://2130706433/",
        "https://0x7f000001/",
        "https://0177.0.0.1/",
        "https://127.1/",
    ] {
        assert!(
            matches!(
                extract_url_origin(bad_url),
                Err(WebviewError::SsrfDenied { .. })
            ),
            "expected SsrfDenied for {bad_url:?}"
        );
    }

    // 2. Literal IP / resolved_ips mismatch and MAX_RESOLVED_IPS cap.
    let public_ip = IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34));
    let mismatch_req = LinkPreviewRequest {
        url: "https://169.254.169.254/latest/meta-data/".to_owned(),
        resolved_ips: vec![public_ip],
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        redirect_hops: Vec::new(),
    };
    assert!(matches!(
        validate_link_preview_request(&mismatch_req, None, 1_000),
        Err(WebviewError::SsrfDenied { .. })
    ));
    let too_many_ips = LinkPreviewRequest {
        url: "https://example.org/".to_owned(),
        resolved_ips: vec![public_ip; MAX_RESOLVED_IPS + 1],
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        redirect_hops: Vec::new(),
    };
    assert!(matches!(
        validate_link_preview_request(&too_many_ips, None, 1_000),
        Err(WebviewError::SsrfDenied { .. })
    ));

    // 3. Card sanitization strips invisible/BiDi chars before secret redaction and scrubs URL.
    let card = sanitize_link_preview_card(
        "https://example.org/?t=AKIAIOSFODNN7EXAMPLE123456",
        "A\u{200B}KIAIOSFODNN7EXAMPLE123456",
        "ghp_\u{202E}abcdefghijklmnopqrstuvwxyz1234567890",
    );
    assert!(!card.url.contains("AKIAIOSFODNN7"));
    assert!(!card.title.contains("AKIAIOSFODNN7"));
    assert!(!card.title.contains('\u{200B}'));
    assert!(!card.description.contains("ghp_"));
    assert!(!card.description.contains('\u{202E}'));

    // 4. WebviewAction::Navigate enforces registered PreviewProxy routes & literal IP SSRF checks,
    // and FileUpload blocks BiDi / ".".
    let now_ns = 1_000_000_000i64;
    let proxy = Arc::new(LoopbackPreviewProxy::new());
    let host = LoopbackPreviewProxy::format_loopback_host("main", "wt-d");
    proxy
        .register_route(
            &PreviewRoute {
                branch_slug: "main".to_owned(),
                worktree_id: "wt-d".to_owned(),
                leased_port: 4173,
                loopback_host: host.clone(),
                expires_ns: now_ns + 60_000_000_000,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("register route: {e}"));
    let prof = BrowserProfileId::parse("deep-prof").unwrap_or_else(|e| panic!("prof: {e}"));
    let engine = IsolatedWebviewEngine::new(Some(proxy), EgressTier::InternetRelay, false);
    assert!(matches!(
        engine.open_profile_sync(WebviewPolicy {
            profile: prof.clone(),
            user_agent_override: Some("UA\u{202E}bad".to_owned()),
            allow_downloads: false,
            preview_proxy_only: false,
        }),
        Err(WebviewError::InvalidUserAgent(_))
    ));
    engine
        .open_profile_sync(WebviewPolicy {
            profile: prof.clone(),
            user_agent_override: None,
            allow_downloads: false,
            preview_proxy_only: false,
        })
        .unwrap_or_else(|e| panic!("open: {e}"));
    for (k, v) in [
        ("bad\r\n", "v"),
        ("a;b", "v"),
        ("a=b", "v"),
        ("k", "v\u{202E}"),
    ] {
        assert!(matches!(
            engine.set_cookie(&prof, k, v),
            Err(WebviewError::Storage(_))
        ));
    }
    assert!(matches!(
        engine.set_storage(&prof, "k\u{202E}", "v"),
        Err(WebviewError::Storage(_))
    ));
    assert!(matches!(
        engine.set_storage(&prof, "k", "v\x07"),
        Err(WebviewError::Storage(_))
    ));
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

    let unreg_local = serde_json::to_string(&WebviewAction::Navigate {
        url: "http://evil-deadbeef.localhost/".to_owned(),
    })
    .unwrap_or_else(|e| panic!("ser: {e}"));
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, &unreg_local),
        Err(WebviewError::PreviewProxyRequired(_))
    ));

    let meta_ip = serde_json::to_string(&WebviewAction::Navigate {
        url: "http://169.254.169.254/latest/meta-data/".to_owned(),
    })
    .unwrap_or_else(|e| panic!("ser: {e}"));
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, &meta_ip),
        Err(WebviewError::SsrfDenied { .. })
    ));

    for bad_name in ["report\u{202E}exe.pdf", "."] {
        let upload = serde_json::to_string(&WebviewAction::FileUpload {
            file_name: bad_name.to_owned(),
            target_origin: format!("http://{host}"),
            user_approved: true,
        })
        .unwrap_or_else(|e| panic!("ser: {e}"));
        assert!(matches!(
            engine.invoke_ref_sync(&prof, &target, &upload),
            Err(WebviewError::Ipc(_))
        ));
    }

    // 5. PDF rejects invalid version and newly blocked active directives; strips BiDi before redaction.
    for bad_pdf in [
        b"%PDF-9.9\n1 0 obj << /Type /Page >> endobj\n".as_slice(),
        b"%PDF-1.7\n/AcroForm << >>".as_slice(),
        b"%PDF-1.7\n/GoToE << >>".as_slice(),
        b"%PDF-1.7\n/Sound << >>".as_slice(),
        b"%PDF-1.7\n/ResetForm << >>".as_slice(),
    ] {
        assert!(
            matches!(
                render_pdf_visual_preview(bad_pdf, 0, 64, 64),
                Err(WebviewError::PdfRejected(_))
            ),
            "expected PdfRejected for {:?}",
            String::from_utf8_lossy(bad_pdf)
        );
    }
    let bidi_pdf =
        b"%PDF-1.7\n1 0 obj << /Type /Catalog /Title (A\xe2\x80\x8bKIAIOSFODNN7EXAMPLE123456) >> endobj\n2 0 obj << /Type /Page >> endobj\n(ghp_\xe2\x80\xaeabcdefghijklmnopqrstuvwxyz1234567890)\n";
    let rendered =
        render_pdf_visual_preview(bidi_pdf, 0, 64, 64).unwrap_or_else(|e| panic!("pdf: {e}"));
    assert!(!rendered.title.contains("AKIAIOSFODNN7"));
    assert!(!rendered.rendered_page.text_excerpt.contains("ghp_"));

    // 6. VaultOrigin and credential length/BiDi bounds.
    for bad_origin in [
        "https://[not-an-ip]",
        "https://[::1%25lo0]",
        "https://example.org.",
        "https://example.org\u{202E}",
    ] {
        assert!(
            matches!(
                VaultOrigin::parse(bad_origin),
                Err(WebviewError::InvalidVaultOrigin(_))
            ),
            "expected InvalidVaultOrigin for {bad_origin:?}"
        );
    }
    let origin =
        VaultOrigin::parse("https://vault.example.org").unwrap_or_else(|e| panic!("origin: {e}"));
    let mut vault = TrustedChromeVault::new();
    assert!(matches!(
        vault.store_credential(
            prof.clone(),
            origin.clone(),
            "alice\u{202E}".to_owned(),
            "pw".to_owned(),
        ),
        Err(WebviewError::Storage(_))
    ));
    assert!(matches!(
        vault.store_credential(
            prof.clone(),
            origin,
            "alice".to_owned(),
            "x".repeat(MAX_VAULT_CREDENTIAL_BYTES + 1),
        ),
        Err(WebviewError::Storage(_))
    ));

    // 7. dispatch_ipc_request rejects Navigate with > MAX_SNAPSHOT_REFS elements.
    let too_many_elems: Vec<IpcElementSeed> = (0..=MAX_SNAPSHOT_REFS)
        .map(|i| IpcElementSeed {
            role: "button".to_owned(),
            accessible_name: format!("b{i}"),
        })
        .collect();
    let resp = dispatch_ipc_request(
        &engine,
        WebviewIpcRequest::Navigate {
            profile: prof,
            url: format!("http://{host}/"),
            resolved_ips: Vec::new(),
            elements: too_many_elems,
        },
    );
    assert!(!resp.ok);
}

#[cfg(unix)]
#[test]
fn uds_ipc_rejects_oversized_frame_and_non_socket_client_target() {
    use srx_webview::{WebviewIpcClient, WebviewIpcServer};
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::path::Path;

    for bad_sock in [
        Path::new("/tmp/../evil.sock"),
        Path::new("/tmp/bad\u{202E}.sock"),
    ] {
        assert!(matches!(
            WebviewIpcServer::bind(bad_sock),
            Err(WebviewError::Ipc(_))
        ));
        assert!(matches!(
            WebviewIpcClient::send(bad_sock, &WebviewIpcRequest::Ping),
            Err(WebviewError::Ipc(_))
        ));
    }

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

#[test]
fn serde_profile_id_vault_action_guards_json_depth_dns_labels_and_invisible_chars() {
    use srx_webview::dispatch_ipc_json;

    // 1. BrowserProfileId custom Deserialize rejects invalid/traversal IDs.
    let too_long = format!("\"{}\"", "a".repeat(65));
    for bad in ["\"../escape\"", "\"UPPER\"", "\"\"", too_long.as_str()] {
        assert!(
            serde_json::from_str::<BrowserProfileId>(bad).is_err(),
            "expected Deserialize error for {bad}"
        );
    }
    let valid_id: BrowserProfileId =
        serde_json::from_str("\"valid_id-1\"").unwrap_or_else(|e| panic!("valid id: {e}"));
    assert_eq!(valid_id.as_str(), "valid_id-1");

    // 2. invoke_ref_sync blocks vault domains in Navigate, SubmitForm, and FileUpload,
    // and blocks ADS/trailing-dot filenames in FileUpload.
    let now_ns = 1_000_000_000i64;
    let proxy = Arc::new(LoopbackPreviewProxy::new());
    let host = LoopbackPreviewProxy::format_loopback_host("main", "wt-v");
    proxy
        .register_route(
            &PreviewRoute {
                branch_slug: "main".to_owned(),
                worktree_id: "wt-v".to_owned(),
                leased_port: 4173,
                loopback_host: host.clone(),
                expires_ns: now_ns + 60_000_000_000,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("register route: {e}"));
    let engine = IsolatedWebviewEngine::new(Some(proxy), EgressTier::InternetRelay, false)
        .with_extra_vault_blocked_domains(vec!["secrets.corp.example".to_owned()]);
    let prof = BrowserProfileId::parse("vault-guard").unwrap_or_else(|e| panic!("prof: {e}"));
    engine
        .open_profile_sync(WebviewPolicy {
            profile: prof.clone(),
            user_agent_override: None,
            allow_downloads: false,
            preview_proxy_only: false,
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

    for blocked_url in [
        "https://vault.1password.com/",
        "https://bitwarden.com/",
        "https://secrets.corp.example/",
    ] {
        let nav = serde_json::to_string(&WebviewAction::Navigate {
            url: blocked_url.to_owned(),
        })
        .unwrap_or_else(|e| panic!("ser nav: {e}"));
        assert!(
            matches!(
                engine.invoke_ref_sync(&prof, &target, &nav),
                Err(WebviewError::VaultDomainBlocked(_))
            ),
            "expected VaultDomainBlocked for Navigate {blocked_url}"
        );

        let submit = serde_json::to_string(&WebviewAction::SubmitForm {
            target_origin: blocked_url.to_owned(),
            user_approved: true,
        })
        .unwrap_or_else(|e| panic!("ser submit: {e}"));
        assert!(
            matches!(
                engine.invoke_ref_sync(&prof, &target, &submit),
                Err(WebviewError::VaultDomainBlocked(_))
            ),
            "expected VaultDomainBlocked for SubmitForm {blocked_url}"
        );

        let upload = serde_json::to_string(&WebviewAction::FileUpload {
            file_name: "notes.txt".to_owned(),
            target_origin: blocked_url.to_owned(),
            user_approved: true,
        })
        .unwrap_or_else(|e| panic!("ser upload: {e}"));
        assert!(
            matches!(
                engine.invoke_ref_sync(&prof, &target, &upload),
                Err(WebviewError::VaultDomainBlocked(_))
            ),
            "expected VaultDomainBlocked for FileUpload {blocked_url}"
        );
    }

    for bad_file in ["notes.txt:stream", "notes."] {
        let upload = serde_json::to_string(&WebviewAction::FileUpload {
            file_name: bad_file.to_owned(),
            target_origin: format!("http://{host}"),
            user_approved: true,
        })
        .unwrap_or_else(|e| panic!("ser bad upload: {e}"));
        assert!(
            matches!(
                engine.invoke_ref_sync(&prof, &target, &upload),
                Err(WebviewError::Ipc(_))
            ),
            "expected Ipc error for FileUpload {bad_file}"
        );
    }

    // 3. JSON nesting depth limit and embedded NUL rejection in dispatch_ipc_json & invoke_ref_sync.
    let deep_json = format!("{}{}", "[".repeat(65), "]".repeat(65));
    let nul_json = "{\"kind\":\"Click\0\"}";
    assert!(!dispatch_ipc_json(&engine, deep_json.as_bytes()).ok);
    assert!(!dispatch_ipc_json(&engine, nul_json.as_bytes()).ok);
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, &deep_json),
        Err(WebviewError::Ipc(_))
    ));
    assert!(matches!(
        engine.invoke_ref_sync(&prof, &target, nul_json),
        Err(WebviewError::Ipc(_))
    ));

    // 4. DNS host/label length and hyphen bounds in extract_url_origin and VaultOrigin::parse.
    let label_64 = "a".repeat(64);
    let host_over_253 = format!(
        "{}.{}.{}.{}.com",
        "a".repeat(63),
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(63)
    );
    for bad_url in [
        "https://-bad.example/".to_owned(),
        "https://bad-.example/".to_owned(),
        format!("https://{label_64}.example/"),
        format!("https://{host_over_253}/"),
        "https://example.org/\u{200B}x".to_owned(),
        "https://example.org/\u{2028}x".to_owned(),
        "https://example.org/\u{E0001}x".to_owned(),
    ] {
        assert!(
            matches!(
                extract_url_origin(&bad_url),
                Err(WebviewError::SsrfDenied { .. })
            ),
            "expected SsrfDenied for {bad_url:?}"
        );
    }
    for bad_origin in [
        "https://-bad.example".to_owned(),
        "https://bad-.example".to_owned(),
        format!("https://{label_64}.example"),
        "https://example.org\u{200B}".to_owned(),
        "https://example.org\u{2028}".to_owned(),
        "https://example.org\u{E0001}".to_owned(),
    ] {
        assert!(
            matches!(
                VaultOrigin::parse(&bad_origin),
                Err(WebviewError::InvalidVaultOrigin(_))
            ),
            "expected InvalidVaultOrigin for {bad_origin:?}"
        );
    }

    // 5. Vault credential rejects invisible username chars and embedded NUL in password.
    let origin =
        VaultOrigin::parse("https://vault.example.org").unwrap_or_else(|e| panic!("origin: {e}"));
    let mut vault = TrustedChromeVault::new();
    for bad_user in ["alice\u{200B}", "bob\u{2060}"] {
        assert!(matches!(
            vault.store_credential(
                prof.clone(),
                origin.clone(),
                bad_user.to_owned(),
                "pw".to_owned(),
            ),
            Err(WebviewError::Storage(_))
        ));
    }
    assert!(matches!(
        vault.store_credential(
            prof.clone(),
            origin,
            "alice".to_owned(),
            "pw\0secret".to_owned(),
        ),
        Err(WebviewError::Storage(_))
    ));

    // 6. validate_policy, set_cookie, and set_storage reject expanded invisible chars.
    for invis in ["\u{200B}", "\u{FEFF}", "\u{2028}", "\u{E0001}"] {
        assert!(matches!(
            engine.open_profile_sync(WebviewPolicy {
                profile: prof.clone(),
                user_agent_override: Some(format!("UA{invis}")),
                allow_downloads: false,
                preview_proxy_only: false,
            }),
            Err(WebviewError::InvalidUserAgent(_))
        ));
        assert!(matches!(
            engine.set_cookie(&prof, &format!("k{invis}"), "v"),
            Err(WebviewError::Storage(_))
        ));
        assert!(matches!(
            engine.set_cookie(&prof, "k", &format!("v{invis}")),
            Err(WebviewError::Storage(_))
        ));
        assert!(matches!(
            engine.set_storage(&prof, &format!("k{invis}"), "v"),
            Err(WebviewError::Storage(_))
        ));
        assert!(matches!(
            engine.set_storage(&prof, "k", &format!("v{invis}")),
            Err(WebviewError::Storage(_))
        ));
    }

    // 7. ProfileStorageLayout::ensure rejects empty, parent-dir traversal, and invisible chars.
    use std::path::Path;
    for bad_base in [
        Path::new(""),
        Path::new("/tmp/../escape-profile"),
        Path::new("/tmp/bad\u{200B}dir"),
    ] {
        assert!(
            matches!(
                ProfileStorageLayout::ensure(bad_base, &prof),
                Err(WebviewError::Storage(_))
            ),
            "expected Storage error for {bad_base:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn uds_bind_rejects_symlink_and_world_writable_unsticky_parent_dirs() {
    use srx_webview::WebviewIpcServer;
    use std::os::unix::fs::{PermissionsExt, symlink};

    let base = std::env::temp_dir().join(format!("srx-wv-parent-{}", Uuid::now_v7()));
    let real_dir = base.join("real");
    let link_dir = base.join("link");
    let open_dir = base.join("open");
    fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir real: {e}"));
    fs::create_dir_all(&open_dir).unwrap_or_else(|e| panic!("mkdir open: {e}"));
    symlink(&real_dir, &link_dir).unwrap_or_else(|e| panic!("symlink: {e}"));
    fs::set_permissions(&open_dir, fs::Permissions::from_mode(0o777))
        .unwrap_or_else(|e| panic!("chmod 0777: {e}"));

    assert!(matches!(
        WebviewIpcServer::bind(&link_dir.join("wv.sock")),
        Err(WebviewError::Ipc(_))
    ));
    assert!(matches!(
        WebviewIpcServer::bind(&open_dir.join("wv.sock")),
        Err(WebviewError::Ipc(_))
    ));

    let _ = fs::remove_dir_all(&base);
}
