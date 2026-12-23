#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening regression tests for `srx-kit` Mermaid/plan declassification, slash flags,
//! strict serde, MCP Apps host, `.srxcap` ring, terminal config importer, and overlay bounds.

#[cfg(unix)]
use srx_kit::fonts::{
    DesktopFontProfile, FontFallbackReason, SHARBH_GO_EXPECTED_FILES,
    load_verified_sidecar_font_bytes, resolve_desktop_font_profile, sha256_hex,
};
use srx_kit::fonts::{
    MAX_SIDECAR_FONT_BYTES, audit_ttf_cleanroom, read_user_global_font_profile_from_text,
};
use srx_kit::{
    A11yAdapter, A11ySemanticBlock, DefaultMcpAppHost, LiveRegionPoliteness,
    MAX_OVERLAY_STACK_DEPTH, MAX_PLAN_DAG_BYTES, MAX_PLAN_DAG_EDGES, MAX_SLASH_COMMAND_BYTES,
    MAX_SRXCAP_RING_BYTES, McpAppHost, McpAppManifest, McpAppUri, OverlayDispatcher, OverlayKind,
    PlanProposalReviewModel, SlashDispatchEnvelope, SrxCapRing, SurfaceError, TerminalImportFormat,
    ThrottledA11yAdapter, TuiFallbackNode, UiStateStore, UiTelemetryEvent, UiTelemetrySink,
    import_terminal_config, parse_mermaid_flowchart_to_board, parse_swarm_slash_command,
    sanitize_mermaid_block,
};
use srx_proto::{
    ActionRisk, ContentDigest, DeclassificationReceipt, PlanItemId, PlanKind, PlanOp,
    PlanProposalBatch, PlanProposalEntry,
};

fn sample_entry(byte: u8, key: &str) -> PlanProposalEntry {
    PlanProposalEntry {
        expected_blake3: None,
        op: PlanOp::CreateTask {
            id: PlanItemId([byte; 16]),
            key: key.to_owned(),
            kind: PlanKind::Task,
            title: "Task".to_owned(),
            priority: None,
            epic: None,
            depends_on: Vec::new(),
            labels: Vec::new(),
            body_cas: None,
        },
    }
}

fn sample_receipt(digest: ContentDigest) -> DeclassificationReceipt {
    DeclassificationReceipt {
        receipt_id: [1u8; 16],
        source_digest: digest,
        destination_scope: "plan/".to_owned(),
        action_risk: ActionRisk::LocalStateWrite,
        approved_by: "sarvex".to_owned(),
        expires_ns: 9_999_999_999,
        signature: [0x33u8; 64],
    }
}

#[test]
fn mermaid_and_plan_proposal_declassification_hardening() -> Result<(), Box<dyn std::error::Error>>
{
    // Invisible/zero-width characters inside Mermaid lines are stripped.
    let obfuscated = [
        "flowchart LR",
        "A --> B",
        "C[\"java\u{200B}script:alert(1)\"]",
        "D[\"data\u{FEFF}:text/html,x\"]",
        "E[\"vb\u{00AD}script:x\"]",
    ]
    .join("\n");
    let cleaned = sanitize_mermaid_block(&obfuscated)?;
    assert_eq!(cleaned, "flowchart LR\nA --> B");

    // Raw oversized input is rejected before stripping fences.
    let huge_fenced = format!("```mermaid\n{}\n```", " ".repeat(MAX_PLAN_DAG_BYTES + 16));
    assert!(matches!(
        parse_mermaid_flowchart_to_board(&huge_fenced),
        Err(SurfaceError::PlanCapExceeded { .. })
    ));

    // Edge parsing is capped at MAX_PLAN_DAG_EDGES.
    let mut many_edges = String::from("flowchart LR\nA[\"A\"]\nB[\"B\"]\n");
    for _ in 0..(MAX_PLAN_DAG_EDGES + 50) {
        many_edges.push_str("A --> B\n");
    }
    let board = parse_mermaid_flowchart_to_board(&many_edges)?;
    assert_eq!(board.edges.len(), MAX_PLAN_DAG_EDGES);

    // PlanProposalReviewModel enforces non-empty selection, receipt validity, and taint preservation.
    let taint_a = ContentDigest([0xAA; 32]);
    let taint_b = ContentDigest([0xBB; 32]);
    let batch = PlanProposalBatch {
        entries: vec![sample_entry(1, "t-1"), sample_entry(2, "t-2")],
        tainted_sources: vec![taint_a],
        bundle_blake3: ContentDigest([0xCC; 32]),
    };

    let mut review = PlanProposalReviewModel::new(
        batch.clone(),
        Some(("al\n".to_owned(), "ex\x1b[31mp".to_owned())),
    );
    let summary = review.render_diff_summary();
    assert!(!summary.contains("\nExpanded alias: /al\n"));
    assert!(!summary.contains('\x1b'));

    // Deselect everything -> error.
    assert!(!review.toggle_entry(0));
    assert!(!review.toggle_entry(1));
    assert!(review.build_apply_request(None).is_err());

    // Select one, supply zero-signature / mismatched / expired / empty-approver receipts -> error.
    assert!(review.toggle_entry(0));
    let refreshed_one = PlanProposalBatch {
        entries: review.selected_entries(),
        tainted_sources: vec![taint_a],
        bundle_blake3: ContentDigest([0xDD; 32]),
    };
    let mut bad_sig = sample_receipt(taint_a);
    bad_sig.signature = [0u8; 64];
    review.confirm_declassification(bad_sig);
    assert!(
        review
            .build_apply_request(Some(refreshed_one.clone()))
            .is_err()
    );

    let mut bad_id = sample_receipt(taint_a);
    bad_id.receipt_id = [0u8; 16];
    review.confirm_declassification(bad_id);
    assert!(
        review
            .build_apply_request(Some(refreshed_one.clone()))
            .is_err()
    );

    let mut bad_approver = sample_receipt(taint_a);
    bad_approver.approved_by = "   ".to_owned();
    review.confirm_declassification(bad_approver);
    assert!(
        review
            .build_apply_request(Some(refreshed_one.clone()))
            .is_err()
    );

    let mut bad_expiry = sample_receipt(taint_a);
    bad_expiry.expires_ns = 0;
    review.confirm_declassification(bad_expiry);
    assert!(
        review
            .build_apply_request(Some(refreshed_one.clone()))
            .is_err()
    );

    let bad_digest = sample_receipt(taint_b);
    review.confirm_declassification(bad_digest);
    assert!(
        review
            .build_apply_request(Some(refreshed_one.clone()))
            .is_err()
    );

    // Valid receipt still rejects dropped tainted_sources or wrong entry count.
    review.confirm_declassification(sample_receipt(taint_a));
    let dropped_taint = PlanProposalBatch {
        entries: review.selected_entries(),
        tainted_sources: Vec::new(),
        bundle_blake3: ContentDigest([0xEE; 32]),
    };
    assert!(review.build_apply_request(Some(dropped_taint)).is_err());
    assert!(review.build_apply_request(Some(batch)).is_err());
    assert!(review.build_apply_request(Some(refreshed_one)).is_ok());

    // Newly introduced tainted_sources in refreshed_batch require declassification.
    let clean_review = PlanProposalReviewModel::new(
        PlanProposalBatch {
            entries: vec![sample_entry(3, "t-3")],
            tainted_sources: Vec::new(),
            bundle_blake3: ContentDigest([0x11; 32]),
        },
        None,
    );
    let newly_tainted = PlanProposalBatch {
        entries: vec![sample_entry(3, "t-3")],
        tainted_sources: vec![taint_b],
        bundle_blake3: ContentDigest([0x22; 32]),
    };
    assert!(
        clean_review
            .build_apply_request(Some(newly_tainted))
            .is_err()
    );
    Ok(())
}

#[test]
fn slash_flags_and_strict_serde_hardening() {
    for forbidden in [
        "/hyperplan --SANDBOX=off topic",
        "/hyperplan --Autonomy=full topic",
        "/hyperplan --tier_3_override topic",
        "/hyperplan --no-sandbox topic",
        "/hyperplan --yolo topic",
        "/hyperplan --dangerously-skip-permissions topic",
        "/hyperplan --epic=\"\" topic",
        "/hyperplan --preset \"   \" topic",
        "/loop --verify \"\" topic",
        "/hyperplan --max-rounds 0 topic",
        "/hyperplan --max-rounds 1001 topic",
        "/hyperplan bad\u{200B}topic",
        "/hyperplan bad\ntopic",
    ] {
        assert!(
            parse_swarm_slash_command(forbidden, None).is_err(),
            "expected error for `{forbidden}`"
        );
    }

    let huge_cmd = format!("/hyperplan {}", "a".repeat(MAX_SLASH_COMMAND_BYTES));
    assert!(parse_swarm_slash_command(&huge_cmd, None).is_err());
    assert!(
        parse_swarm_slash_command(
            "/hyperplan ok",
            Some(("h\n".to_owned(), "/hyperplan".to_owned()))
        )
        .is_err()
    );

    // Unknown JSON fields rejected by strict serde.
    let bad_state = br#"{"schema_ver":1,"repo_root_hash":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"mode":"ThreadFirst","left_rail_open":true,"split_ratios":[0.5,0.5],"extra":1}"#;
    assert!(UiStateStore::decode_bounded(bad_state).is_err());

    let bad_env = br#"{"command":"Hyperplan","rpc_kind":1,"args":{"topic":"x"},"expanded_from_alias":null,"smuggled":true}"#;
    assert!(serde_json::from_slice::<SlashDispatchEnvelope>(bad_env).is_err());
}

#[test]
fn mcp_host_srxcap_term_import_and_overlay_hardening() -> Result<(), Box<dyn std::error::Error>> {
    let mut host = DefaultMcpAppHost::new();
    for bad_uri in [
        "ui://user@panel",
        "ui://panel%252e%252e",
        "ui://panel%0aheader",
        "ui://panel%0dheader",
        "ui://panel\u{200B}x",
    ] {
        assert!(matches!(
            host.mount(McpAppManifest {
                uri: McpAppUri(bad_uri.to_owned()),
                title: "Widget".to_owned(),
                mime_type: "text/html".to_owned(),
                max_payload_bytes: 128,
                requested_caps: Vec::new(),
                tui_fallback: Vec::new(),
            }),
            Err(SurfaceError::InvalidWidgetUri { .. })
        ));
    }

    for bad_node in [
        TuiFallbackNode::Text("x".repeat(1_025)),
        TuiFallbackNode::Heading("bad\x07title".to_owned()),
        TuiFallbackNode::ActionButton {
            action_id: "   ".to_owned(),
            label: "Run".to_owned(),
            destructive: false,
        },
        TuiFallbackNode::Table {
            headers: (0..33).map(|i| format!("h{i}")).collect(),
            rows: Vec::new(),
        },
    ] {
        assert!(
            host.mount(McpAppManifest {
                uri: McpAppUri("ui://panel".to_owned()),
                title: "Widget".to_owned(),
                mime_type: "text/html".to_owned(),
                max_payload_bytes: 128,
                requested_caps: Vec::new(),
                tui_fallback: vec![bad_node],
            })
            .is_err()
        );
    }

    let id = host.mount(McpAppManifest {
        uri: McpAppUri("ui://panel".to_owned()),
        title: "Panel".to_owned(),
        mime_type: "application/json".to_owned(),
        max_payload_bytes: 128,
        requested_caps: Vec::new(),
        tui_fallback: vec![TuiFallbackNode::ActionButton {
            action_id: "run".to_owned(),
            label: "Run".to_owned(),
            destructive: false,
        }],
    })?;
    for non_obj in [&b"[1,2]"[..], &b"\"str\""[..], &b"42"[..], &b"null"[..]] {
        assert!(host.handle_widget_message(id, non_obj, 1).is_err());
    }
    assert!(host.handle_widget_message(id, b"{\"ok\":1}", 1).is_ok());

    let fallback_id = host.mount(McpAppManifest {
        uri: McpAppUri("ui://metrics/overview".to_owned()),
        title: "Metrics".to_owned(),
        mime_type: "application/vnd.srx.fallback+json".to_owned(),
        max_payload_bytes: 128,
        requested_caps: Vec::new(),
        tui_fallback: vec![TuiFallbackNode::Heading("Latency".to_owned())],
    })?;
    assert!(fallback_id > 0);

    // SrxCapRing drops > MAX_SRXCAP_RING_BYTES before allocating/redacting.
    let mut ring = SrxCapRing::new(512);
    ring.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ui".to_owned(),
        detail: "x".repeat(MAX_SRXCAP_RING_BYTES + 1),
        pinned_startup: false,
    });
    assert_eq!(ring.ring_bytes(), 0);

    // Terminal importer blocks new unsafe directives, quoted/list keys, and ZWSP-obfuscated subst.
    let imported = import_terminal_config(
        TerminalImportFormat::OrcaYaml,
        "\"command\": /bin/sh\n- exec: /bin/bash\ngeninclude: foo.conf\nglobinclude: '*.conf'\nenvinclude: env\nexe_search_path: /tmp\ntheme: \"$\u{200B}(id)\"\n",
    )?;
    assert_eq!(imported.theme_name, None);
    for expected in [
        "command",
        "exec",
        "geninclude",
        "globinclude",
        "envinclude",
        "exe_search_path",
        "theme",
    ] {
        assert!(
            imported.ignored_unsafe_keys.contains(&expected.to_owned()),
            "missing ignored key `{expected}` in {:?}",
            imported.ignored_unsafe_keys
        );
    }

    // OverlayDispatcher caps stack depth and keeps protected bottom overlay intact.
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::ApprovalCard);
    for _ in 0..(MAX_OVERLAY_STACK_DEPTH + 10) {
        overlays.push(OverlayKind::Palette);
    }
    assert_eq!(overlays.len(), MAX_OVERLAY_STACK_DEPTH);
    while overlays.handle_escape().is_some() {}
    assert_eq!(overlays.len(), 1);

    // ThrottledA11yAdapter strips ZWJ (\u{200D}) and sanitizes enqueued semantic blocks.
    let mut a11y = ThrottledA11yAdapter::default();
    let _ = a11y.announce_live_region(LiveRegionPoliteness::Polite, "ok\u{200D}done");
    assert_eq!(a11y.live_announcements()[0].message, "okdone");
    a11y.enqueue_semantic_block(A11ySemanticBlock {
        id: 1,
        role: "log\x07".to_owned(),
        label: "key ghp_1234567890abcdef".to_owned(),
        osc133_zone: Some('C'),
        osc7501_state: Some("running\u{200D}".to_owned()),
        collapsed: false,
    });
    assert!(a11y.flush_if_due(100));
    Ok(())
}

fn sfnt_checksum_test(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < data.len() {
        let b0 = data.get(i).copied().unwrap_or(0);
        let b1 = data.get(i + 1).copied().unwrap_or(0);
        let b2 = data.get(i + 2).copied().unwrap_or(0);
        let b3 = data.get(i + 3).copied().unwrap_or(0);
        sum = sum.wrapping_add(u32::from_be_bytes([b0, b1, b2, b3]));
        i += 4;
    }
    sum
}

fn synthetic_ttf_with_name_bounds(license: &str, string_len_override: Option<u16>) -> Vec<u8> {
    let mut name = Vec::new();
    let lic_bytes: Vec<u8> = license.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let rec_len = string_len_override.unwrap_or(lic_bytes.len() as u16);
    name.extend_from_slice(&0u16.to_be_bytes());
    name.extend_from_slice(&1u16.to_be_bytes());
    name.extend_from_slice(&18u16.to_be_bytes());
    name.extend_from_slice(&3u16.to_be_bytes());
    name.extend_from_slice(&1u16.to_be_bytes());
    name.extend_from_slice(&0x0409u16.to_be_bytes());
    name.extend_from_slice(&13u16.to_be_bytes());
    name.extend_from_slice(&rec_len.to_be_bytes());
    name.extend_from_slice(&0u16.to_be_bytes());
    name.extend_from_slice(&lic_bytes);
    while !name.len().is_multiple_of(4) {
        name.push(0);
    }

    let mut head = vec![0u8; 54];
    head[12..16].copy_from_slice(&0x5F0F_3CF5u32.to_be_bytes());
    let head_off = 12 + 32;
    let name_off = head_off + 56;
    let mut out = vec![0u8; name_off + name.len()];
    out[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    out[4..6].copy_from_slice(&2u16.to_be_bytes());
    out[12..16].copy_from_slice(b"head");
    out[16..20].copy_from_slice(&sfnt_checksum_test(&head).to_be_bytes());
    out[20..24].copy_from_slice(&(head_off as u32).to_be_bytes());
    out[24..28].copy_from_slice(&54u32.to_be_bytes());
    out[28..32].copy_from_slice(b"name");
    out[32..36].copy_from_slice(&sfnt_checksum_test(&name).to_be_bytes());
    out[36..40].copy_from_slice(&(name_off as u32).to_be_bytes());
    out[40..44].copy_from_slice(&(name.len() as u32).to_be_bytes());
    out[head_off..head_off + 54].copy_from_slice(&head);
    out[name_off..name_off + name.len()].copy_from_slice(&name);
    let adj = 0xB1B0_AFBAu32.wrapping_sub(sfnt_checksum_test(&out));
    out[head_off + 8..head_off + 12].copy_from_slice(&adj.to_be_bytes());
    out
}

#[test]
fn sidecar_fonts_hardening() {
    // 1. Obfuscated OFL (zero-width / NUL), out-of-bounds name offset, and oversized font buffer.
    let zwsp_ofl = synthetic_ttf_with_name_bounds("O\u{200B}FL-1.1", None);
    assert!(audit_ttf_cleanroom(&zwsp_ofl).is_err());

    let nul_ofl = synthetic_ttf_with_name_bounds("O\0F\0L-1.1", None);
    assert!(audit_ttf_cleanroom(&nul_ofl).is_err());

    let oob_name = synthetic_ttf_with_name_bounds("MIT", Some(1024));
    assert!(audit_ttf_cleanroom(&oob_name).is_err());

    let oversized = vec![0u8; (MAX_SIDECAR_FONT_BYTES as usize) + 1];
    assert!(audit_ttf_cleanroom(&oversized).is_err());

    // 2. Reject control-character and BiDi-override font_profile slugs.
    assert_eq!(
        read_user_global_font_profile_from_text("[fonts]\nfont_profile = \"sharbh-nf\x07\"\n"),
        None
    );
    assert_eq!(
        read_user_global_font_profile_from_text("[fonts]\nfont_profile = \"sharbh\u{202E}nf\"\n"),
        None
    );
    assert_eq!(
        read_user_global_font_profile_from_text("[fonts]\nfont_profile = \"sharbh\u{200B}-go\"\n"),
        None
    );

    // 3. Unix symlink rejection on sidecar font, MANIFEST.toml, and post-resolution replacement.
    #[cfg(unix)]
    {
        use std::fs;
        use std::os::unix::fs::symlink;

        let bsd = synthetic_ttf_with_name_bounds("BSD-3-Clause", None);
        let bsd_sha = sha256_hex(&bsd);
        let base = std::env::temp_dir().join(format!("srx-kit-font-hard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real_dir = base.join("real");
        let sym_font_dir = base.join("sym-font");
        let sym_manifest_dir = base.join("sym-manifest");
        for d in [&real_dir, &sym_font_dir, &sym_manifest_dir] {
            if let Err(e) = fs::create_dir_all(d) {
                panic!("create_dir_all {}: {e}", d.display());
            }
        }

        let mut manifest = String::from("schema_version = 1\n");
        for file in SHARBH_GO_EXPECTED_FILES {
            let _ = fs::write(real_dir.join(file), &bsd);
            manifest.push_str(&format!(
                "\n[[fonts]]\nfile = \"{file}\"\nsha256 = \"{bsd_sha}\"\n"
            ));
        }
        let _ = fs::write(real_dir.join("MANIFEST.toml"), &manifest);

        // Symlinked sidecar .ttf must fail closed with SidecarIncomplete.
        for file in SHARBH_GO_EXPECTED_FILES {
            if *file == "Go-Regular.ttf" {
                let _ = symlink(real_dir.join(file), sym_font_dir.join(file));
            } else {
                let _ = fs::write(sym_font_dir.join(file), &bsd);
            }
        }
        let _ = fs::write(sym_font_dir.join("MANIFEST.toml"), &manifest);
        let res_sym_font =
            resolve_desktop_font_profile("sharbh-go", std::slice::from_ref(&sym_font_dir));
        assert_eq!(res_sym_font.effective, DesktopFontProfile::SystemNative);
        assert_eq!(
            res_sym_font.fallback_reason,
            Some(FontFallbackReason::SidecarIncomplete)
        );

        // Symlinked MANIFEST.toml must fail closed with DigestMismatch (not silently skipped).
        for file in SHARBH_GO_EXPECTED_FILES {
            let _ = fs::write(sym_manifest_dir.join(file), &bsd);
        }
        let _ = symlink(
            real_dir.join("MANIFEST.toml"),
            sym_manifest_dir.join("MANIFEST.toml"),
        );
        let res_sym_manifest =
            resolve_desktop_font_profile("sharbh-go", std::slice::from_ref(&sym_manifest_dir));
        assert_eq!(res_sym_manifest.effective, DesktopFontProfile::SystemNative);
        assert_eq!(
            res_sym_manifest.fallback_reason,
            Some(FontFallbackReason::DigestMismatch)
        );

        // Post-resolution replacement with symlink must fail closed in load_verified_sidecar_font_bytes.
        let resolved = resolve_desktop_font_profile("sharbh-go", std::slice::from_ref(&real_dir));
        assert_eq!(resolved.effective, DesktopFontProfile::SharbhGo);
        let backup = base.join("Go-Regular.ttf.bak");
        let target = real_dir.join("Go-Regular.ttf");
        let _ = fs::rename(&target, &backup);
        let _ = symlink(&backup, &target);
        assert!(load_verified_sidecar_font_bytes(&resolved).is_err());

        let _ = fs::remove_dir_all(&base);
    }
}
