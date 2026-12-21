use proptest::prelude::*;
use srx_editor::KeymapMode;
use srx_kit::{
    A11yAdapter, A11ySemanticBlock, AdaptiveFramePacer, BreakpointClass, ContextAuditSnapshot,
    ContextKeyExpr, ContextSegment, ContextSegmentKind, DefaultMcpAppHost, DefaultRenderGuard,
    DiffReviewController, DiffScopeMode, DpadDir, HeadlessDiffReview, KeybindingResolver,
    LayoutTree, MAX_NAV_HISTORY_ENTRIES, MAX_PENDING_A11Y_BLOCKS, MAX_WIDGET_FRAME_BYTES,
    MAX_WIDGET_MSGS_PER_SEC, McpAppHost, McpAppManifest, McpAppUri, NavHistory, NormalizedTileGrid,
    OverlayDispatcher, OverlayKind, PacingTier, PaneId, PaneKind, PlanBoardModel, PlanEdge,
    PlanNode, RenderBudget, RenderGuard, ResourceMetricKind, ResourceSparkline, ReviewHunkEntry,
    SafeViewportRect, SrxCapRing, SurfaceChoice, SurfaceError, SurfaceSelector,
    TV_OVERSCAN_PERCENT, TabArbitrationPolicy, TabOwner, ThrottledA11yAdapter, TileSlot,
    TuiFallbackNode, TvSanitizedView, UiIntent, UiStateStore, UiTelemetryEvent, UiTelemetrySink,
    WEB_GPU_REINIT_BUDGET_MS, WebGpuFailoverState, WebGpuFallbackReason, WebRenderBackend,
    WorkspaceMode, overscan_safe_rect, resolve_tab, sanitize_mermaid_block,
};
use srx_proto::ChangeId;
use std::collections::BTreeSet;

#[test]
fn ver_surf_06_07_26_27_a11y_mcp_morph_and_overlay() {
    let mut a11y = ThrottledA11yAdapter::default();
    a11y.enqueue_semantic_block(A11ySemanticBlock {
        id: 1,
        role: "log".to_owned(),
        label: "Build".to_owned(),
        osc133_zone: Some('C'),
        osc7501_state: None,
        collapsed: false,
    });
    assert!(a11y.flush_if_due(100));
    a11y.enqueue_semantic_block(A11ySemanticBlock {
        id: 2,
        role: "log".to_owned(),
        label: "Build".to_owned(),
        osc133_zone: Some('C'),
        osc7501_state: None,
        collapsed: false,
    });
    assert!(!a11y.flush_if_due(120));
    assert!(a11y.flush_if_due(200));
    a11y.flush_focus_change(1);
    assert_eq!(a11y.immediate_focus_flushes, 1);

    let mut host = DefaultMcpAppHost::new();
    assert!(matches!(
        host.mount(McpAppManifest {
            uri: McpAppUri("https://evil.example".to_owned()),
            title: "Bad".to_owned(),
            mime_type: "text/html".to_owned(),
            max_payload_bytes: 1024,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        }),
        Err(SurfaceError::InvalidWidgetUri { .. })
    ));
    let id = host
        .mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "Panel".to_owned(),
            mime_type: "text/html;profile=mcp-app".to_owned(),
            max_payload_bytes: 1024,
            requested_caps: Vec::new(),
            tui_fallback: vec![TuiFallbackNode::Heading("Summary".to_owned())],
        })
        .unwrap_or_else(|e| panic!("mount: {e}"));
    assert!(matches!(
        host.handle_widget_message(id, &vec![b'a'; MAX_WIDGET_FRAME_BYTES + 1], 1),
        Err(SurfaceError::WidgetFrameTooLarge { .. })
    ));
    for _ in 0..MAX_WIDGET_MSGS_PER_SEC {
        assert!(host.handle_widget_message(id, b"{}", 2).is_ok());
    }
    assert!(matches!(
        host.handle_widget_message(id, b"{}", 2),
        Err(SurfaceError::WidgetRateLimited { .. })
    ));
    assert_eq!(host.active_count(), 0);

    // 50x ThreadFirst <-> IdeFull morph preserves cursor, PTY, and ChangeId.
    let mut tree = LayoutTree::new(1440);
    tree.panes[1].cursor_line = 77;
    tree.panes[1].active_change_id = Some(ChangeId([9u8; 16]));
    for _ in 0..50 {
        let _ = tree.morph();
    }
    assert_eq!(tree.mode, WorkspaceMode::ThreadFirst);
    assert_eq!(tree.panes[1].cursor_line, 77);
    assert_eq!(tree.panes[1].active_change_id, Some(ChangeId([9u8; 16])));
    assert_eq!(tree.panes[2].pty_session_id, Some(100));

    // Overlay LIFO stack protects ApprovalCard and UndoToast from Esc.
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::UndoToast);
    overlays.push(OverlayKind::ApprovalCard);
    overlays.push(OverlayKind::Palette);
    assert!(overlays.webview_occluded());
    assert_eq!(overlays.handle_escape(), Some(OverlayKind::Palette));
    assert_eq!(overlays.handle_escape(), None);
    assert_eq!(overlays.len(), 2);
}

#[test]
fn ver_surf_15_19_21_23_33_49_50_60_tv_diff_dag_and_srxcap() {
    let grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 2,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 3,
                row: 1,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(grid.verify_dpad_reachability());
    assert_eq!(grid.tile_at(1, 0), Some(1));
    let tv = TvSanitizedView::new("CI", "OK", 2, 75, None);
    assert_eq!(tv.overscan_margin_pct, 5);
    assert!(tv.stale);
    assert_eq!(tv.status_badge, "STALE");
    assert_eq!(tv.authorize_mutation(), Err(SurfaceError::TvKioskReadOnly));

    let mut diff = HeadlessDiffReview::default();
    diff.set_scope(DiffScopeMode::LastTurnOnly);
    diff.hunks.push(ReviewHunkEntry {
        path: "a.rs".to_owned(),
        text: "+human".to_owned(),
        is_human_edit: true,
        change_id: ChangeId([1u8; 16]),
    });
    diff.hunks.push(ReviewHunkEntry {
        path: "b.rs".to_owned(),
        text: "+agent".to_owned(),
        is_human_edit: false,
        change_id: ChangeId([2u8; 16]),
    });
    let toast = diff
        .reject_all()
        .unwrap_or_else(|e| panic!("reject_all: {e}"));
    assert_eq!(diff.hunks.len(), 1);
    assert!(diff.hunks[0].is_human_edit);
    diff.set_toast_paused(true);
    diff.tick_toast_ms(20_000);
    assert!(diff.active_toast.is_some());
    assert!(diff.restore_toast(toast.toast_id).is_ok());
    assert_eq!(diff.hunks.len(), 2);

    let mut spark = ResourceSparkline::new(ResourceMetricKind::RamBytes, 3);
    spark.push(10);
    spark.push(20);
    spark.push(30);
    spark.push(40);
    assert_eq!(spark.samples, vec![20, 30, 40]);

    let mut plan = PlanBoardModel::new();
    plan.nodes.push(PlanNode {
        id: "a".to_owned(),
        label: "A".to_owned(),
        epic: "e1".to_owned(),
        status: "done".to_owned(),
    });
    plan.nodes.push(PlanNode {
        id: "b".to_owned(),
        label: "B".to_owned(),
        epic: "e1".to_owned(),
        status: "todo".to_owned(),
    });
    plan.edges.push(PlanEdge {
        from: "a".to_owned(),
        to: "b".to_owned(),
        cycle_conflict: false,
    });
    plan.edges.push(PlanEdge {
        from: "b".to_owned(),
        to: "a".to_owned(),
        cycle_conflict: false,
    });
    let layout = plan.compute_layout(true, &[]);
    assert!(layout.cycle_edges >= 1);

    let cleaned = sanitize_mermaid_block(
        "flowchart LR\n%%{init: {}}%%\nclick A \"https://evil\"\nA[\"OK\"] --> B[\"Go\"]\n<div>x</div>",
    )
    .unwrap_or_else(|e| panic!("sanitize: {e}"));
    assert!(!cleaned.contains("click "));
    assert!(!cleaned.contains("init"));
    assert!(!cleaned.contains("<div>"));
    assert!(cleaned.contains("A[\"OK\"] --> B[\"Go\"]"));

    let mut cap = SrxCapRing::default();
    cap.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "boot".to_owned(),
        detail: "key=ghp_1234567890abcdef".to_owned(),
        pinned_startup: true,
    });
    let exported = cap.export_lines().unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(exported.len(), 1);
    assert!(exported[0].contains("[REDACTED:SRX]"));

    let resolver = KeybindingResolver::with_defaults();
    let flags = BTreeSet::new();
    assert_eq!(
        resolver.resolve("Cmd+Alt+M", KeymapMode::Cua, &flags),
        Some("workspace.morph")
    );
    assert_eq!(
        resolver.resolve("SPC w m", KeymapMode::Vim, &flags),
        Some("workspace.morph")
    );
    assert_eq!(
        SurfaceSelector::select(None, true, true, true, false),
        SurfaceChoice::Tui
    );
    assert_eq!(
        BreakpointClass::from_width_px(500),
        BreakpointClass::Compact
    );
    assert_eq!(
        BreakpointClass::from_width_px(1440),
        BreakpointClass::Expanded
    );

    let mut nav = NavHistory::default();
    nav.push("a.rs");
    nav.push("b.rs");
    assert_eq!(nav.back(), Some("a.rs"));
    assert_eq!(nav.forward(), Some("b.rs"));

    let mut guard = DefaultRenderGuard::default();
    guard.record_paint(PaneId(1), PaneKind::Editor, 100);
    assert!(
        guard
            .assert_budget(PaneId(1), &RenderBudget::default())
            .is_ok()
    );
    guard.record_paint(PaneId(1), PaneKind::Editor, 100);
    assert!(matches!(
        guard.assert_budget(PaneId(1), &RenderBudget::default()),
        Err(SurfaceError::RenderBudgetExceeded { .. })
    ));

    let state = UiStateStore::default();
    let bytes = state
        .encode_bounded()
        .unwrap_or_else(|e| panic!("encode: {e}"));
    assert_eq!(UiStateStore::decode_bounded(&bytes), Ok(state));

    let _seg = ContextSegment {
        kind: ContextSegmentKind::SystemPrompt,
        label: "sys".to_owned(),
        bytes: 100,
        tokens: 25,
    };
}

#[test]
fn kit_hardening_mcp_srxcap_mermaid_overlay_tv_and_state() {
    let mut host = DefaultMcpAppHost::new();
    for bad_uri in [
        "ui://",
        "ui://../escape",
        "ui://a/./b",
        "ui://panel with space",
        "ui://panel?q=1",
        "ui://panel#frag",
        "ui://panel\\x",
    ] {
        assert!(
            matches!(
                host.mount(McpAppManifest {
                    uri: McpAppUri(bad_uri.to_owned()),
                    title: "Widget".to_owned(),
                    mime_type: "text/html".to_owned(),
                    max_payload_bytes: 128,
                    requested_caps: Vec::new(),
                    tui_fallback: Vec::new(),
                }),
                Err(SurfaceError::InvalidWidgetUri { .. })
            ),
            "expected InvalidWidgetUri for {bad_uri}"
        );
    }

    assert!(
        host.mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "image/svg+xml".to_owned(),
            max_payload_bytes: 128,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .is_err()
    );

    let id = host
        .mount(McpAppManifest {
            uri: McpAppUri("ui://panel/sub".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "application/json".to_owned(),
            max_payload_bytes: 16,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .unwrap_or_else(|e| panic!("mount: {e}"));

    // Per-manifest payload cap.
    assert!(matches!(
        host.handle_widget_message(id, b"{\"k\":\"0123456789abcdef\"}", 10),
        Err(SurfaceError::WidgetFrameTooLarge { cap: 16, .. })
    ));

    // Invalid JSON rejected.
    assert!(matches!(
        host.handle_widget_message(id, b"{bad", 10),
        Err(SurfaceError::Platform(_))
    ));

    // Oscillating window_sec cannot bypass rate limit.
    for i in 1..MAX_WIDGET_MSGS_PER_SEC {
        let seq_sec = if i % 2 == 0 { 9 } else { 10 };
        assert!(host.handle_widget_message(id, b"{}", seq_sec).is_ok());
    }
    assert!(matches!(
        host.handle_widget_message(id, b"{}", 1),
        Err(SurfaceError::WidgetRateLimited { .. })
    ));
    assert_eq!(host.active_count(), 0);

    // SrxCapRing: redact category, strip newlines, drop oversized event, enforce monotonic sec.
    let mut cap = SrxCapRing::new(64);
    cap.record(UiTelemetryEvent {
        timestamp_sec: 10,
        category: "cat".to_owned(),
        detail: "x".repeat(80),
        pinned_startup: false,
    });
    assert_eq!(cap.ring_bytes(), 0); // oversized relative to 64 B cap
    cap.record(UiTelemetryEvent {
        timestamp_sec: 10,
        category: "ui".to_owned(),
        detail: "ok\nnext".to_owned(),
        pinned_startup: false,
    });
    cap.record(UiTelemetryEvent {
        timestamp_sec: 5, // older timestamp rejected
        category: "ui".to_owned(),
        detail: "stale".to_owned(),
        pinned_startup: false,
    });
    let lines = cap.export_lines().unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].contains('\n') && !lines[0].contains('\r'));
    let mut cap_cat = SrxCapRing::new(512);
    cap_cat.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ghp_1234567890abcdef".to_owned(),
        detail: "x\ny".to_owned(),
        pinned_startup: false,
    });
    let cat_lines = cap_cat
        .export_lines()
        .unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(cat_lines.len(), 1);
    assert!(cat_lines[0].contains("[REDACTED:SRX]"));
    assert!(!cat_lines[0].contains('\n'));

    // OverlayDispatcher: Esc must not dismiss Palette behind ApprovalCard.
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::Palette);
    overlays.push(OverlayKind::ApprovalCard);
    assert_eq!(overlays.handle_escape(), None);
    assert_eq!(overlays.len(), 2);

    // Deeply nested ContextKeyExpr fails closed without stack overflow.
    let mut expr = ContextKeyExpr::Flag("ok".to_owned());
    for _ in 0..80 {
        expr = ContextKeyExpr::Not(Box::new(expr));
    }
    let mut flags = BTreeSet::new();
    flags.insert("ok".to_owned());
    assert!(!expr.eval(&flags));

    // ThrottledA11yAdapter bounds pending buffer.
    let mut a11y = ThrottledA11yAdapter::default();
    for i in 0..(MAX_PENDING_A11Y_BLOCKS as u64 + 50) {
        a11y.enqueue_semantic_block(A11ySemanticBlock {
            id: i,
            role: "log".to_owned(),
            label: "item".to_owned(),
            osc133_zone: None,
            osc7501_state: None,
            collapsed: false,
        });
    }
    assert!(a11y.flush_if_due(1_000));

    // Mermaid sanitizer blocks multi-statement `; click`, `%%{`, `data:`, `vbscript:`, control chars.
    let dangerous = "\
flowchart LR
A[\"Safe\"] --> B[\"Node\"]
A --> B; click A \"https://evil\"
%%{ init: { 'theme': 'base' } }%%
C[\"data:text/html,x\"]
D[\"vbscript:msgbox(1)\"]
E[\"bad\x07ctrl\"]
";
    let cleaned = sanitize_mermaid_block(dangerous).unwrap_or_else(|e| panic!("mermaid: {e}"));
    assert!(cleaned.contains("A[\"Safe\"] --> B[\"Node\"]"));
    assert!(!cleaned.contains("click"));
    assert!(!cleaned.contains("%%{"));
    assert!(!cleaned.contains("data:"));
    assert!(!cleaned.contains("vbscript:"));
    assert!(!cleaned.contains("bad"));

    // PlanBoardModel ignores dangling edges when flagging cycles.
    let mut plan = PlanBoardModel::new();
    plan.nodes.push(PlanNode {
        id: "a".to_owned(),
        label: "A".to_owned(),
        epic: "e1".to_owned(),
        status: "todo".to_owned(),
    });
    plan.edges.push(PlanEdge {
        from: "a".to_owned(),
        to: "missing".to_owned(),
        cycle_conflict: true,
    });
    let layout = plan.compute_layout(true, &[]);
    assert_eq!(layout.cycle_edges, 0);
    assert!(!plan.edges[0].cycle_conflict);

    // TvSanitizedView scrubs secrets and control characters.
    let tv = TvSanitizedView::new(
        "CI ghp_1234567890abcdef\n\x1b",
        "OK ghp_1234567890abcdef\r",
        5,
        10,
        None,
    );
    assert!(tv.title.contains("[REDACTED:SRX]"));
    assert!(tv.status_badge.contains("[REDACTED:SRX]"));
    assert!(!tv.title.chars().any(char::is_control));
    assert!(!tv.status_badge.chars().any(char::is_control));

    // NormalizedTileGrid rejects duplicate IDs.
    let dup_grid = NormalizedTileGrid {
        cols: 2,
        rows: 1,
        tiles: vec![
            TileSlot {
                id: 7,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 7,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(!dup_grid.verify_dpad_reachability());

    // UiStateStore rejects invalid split_ratios.
    let mut bad_state = UiStateStore {
        split_ratios: vec![0.0, 0.5],
        ..Default::default()
    };
    assert!(bad_state.encode_bounded().is_err());
    bad_state.split_ratios = vec![f32::NAN];
    assert!(bad_state.encode_bounded().is_err());

    // NavHistory respects MAX_NAV_HISTORY_ENTRIES.
    let mut nav = NavHistory::default();
    for i in 0..(MAX_NAV_HISTORY_ENTRIES + 20) {
        nav.push(format!("file_{i}.rs"));
    }
    assert_eq!(nav.entries.len(), MAX_NAV_HISTORY_ENTRIES);
    assert_eq!(nav.cursor, MAX_NAV_HISTORY_ENTRIES - 1);

    // ContextAuditSnapshot saturates and clamps non-finite/negative throughput.
    let snap = ContextAuditSnapshot::from_segments(
        vec![
            ContextSegment {
                kind: ContextSegmentKind::Rules,
                label: "a".to_owned(),
                bytes: u64::MAX,
                tokens: u64::MAX,
            },
            ContextSegment {
                kind: ContextSegmentKind::Memory,
                label: "b".to_owned(),
                bytes: 10,
                tokens: 5,
            },
        ],
        f32::NAN,
    );
    assert_eq!(snap.total_bytes, u64::MAX);
    assert_eq!(snap.total_tokens, u64::MAX);
    assert_eq!(snap.tokens_per_sec, 0.0);

    // ResourceSparkline survives caller-mutated max_samples = 0.
    let mut spark = ResourceSparkline::new(ResourceMetricKind::CpuPct, 2);
    spark.max_samples = 0;
    spark.push(1);
    spark.push(2);
    assert_eq!(spark.samples, vec![2]);
}

#[test]
fn ver_surf_50_tv_navigation_overscan_focus_and_bounds() {
    // Spanning left tile (id 1) sits beside stacked tiles (id 2 top, id 3 bottom).
    let grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 2,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 3,
                row: 1,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(grid.verify_dpad_reachability());
    // Tie-break picks lowest (row, col, id).
    assert_eq!(grid.navigate(1, DpadDir::Right), Some(2));
    assert_eq!(grid.navigate(2, DpadDir::Down), Some(3));
    assert_eq!(grid.navigate(3, DpadDir::Up), Some(2));
    assert_eq!(grid.navigate(2, DpadDir::Left), Some(1));
    assert_eq!(grid.navigate(3, DpadDir::Left), Some(1));
    assert_eq!(grid.navigate(1, DpadDir::Left), None);

    // Focus retention keeps live tile or falls back to lowest (row, col, id).
    assert_eq!(grid.retain_focus_after_update(3, &grid.tiles), Some(3));
    let updated = vec![grid.tiles[2].clone(), grid.tiles[1].clone()];
    assert_eq!(grid.retain_focus_after_update(1, &updated), Some(2));
    assert_eq!(grid.retain_focus_after_update(1, &[]), None);

    // 5% overscan safe viewport for 1080p.
    assert_eq!(TV_OVERSCAN_PERCENT, 5);
    assert_eq!(
        overscan_safe_rect(1920, 1080),
        SafeViewportRect {
            x: 96,
            y: 54,
            width: 1728,
            height: 972,
        }
    );

    // Zero dimensions rejected when tiles exist.
    let zero_dims = NormalizedTileGrid {
        cols: 0,
        rows: 1,
        tiles: vec![TileSlot {
            id: 1,
            row: 0,
            col: 0,
            row_span: 1,
            col_span: 1,
        }],
    };
    assert!(!zero_dims.verify_dpad_reachability());

    // Out-of-bounds tile rejected.
    let oob_grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![TileSlot {
            id: 1,
            row: 0,
            col: 1,
            row_span: 1,
            col_span: 2,
        }],
    };
    assert!(!oob_grid.verify_dpad_reachability());

    // Completely obscured tile rejected.
    let obscured_grid = NormalizedTileGrid {
        cols: 1,
        rows: 1,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(!obscured_grid.verify_dpad_reachability());
}

proptest! {
    #[test]
    fn dense_tv_grid_forms_single_tarjan_scc(cols in 1u8..=4, rows in 1u8..=4) {
        let mut tiles = Vec::new();
        let mut id = 1u64;
        for r in 0..rows {
            for c in 0..cols {
                tiles.push(TileSlot {
                    id,
                    row: r,
                    col: c,
                    row_span: 1,
                    col_span: 1,
                });
                id += 1;
            }
        }
        let grid = NormalizedTileGrid { cols, rows, tiles };
        prop_assert!(grid.verify_dpad_reachability());
    }
}

#[test]
fn u03_tab_arbitration_and_ctrl_space_reservation() {
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, false, false),
        TabOwner::EditorIndent
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, true, false),
        TabOwner::LspMenu
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, false, true),
        TabOwner::Zeta2Prediction
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, true, true),
        TabOwner::LspMenu
    );

    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, false, false),
        TabOwner::EditorIndent
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, true, false),
        TabOwner::LspMenu
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, false, true),
        TabOwner::Zeta2Prediction
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, true, true),
        TabOwner::Zeta2Prediction
    );

    for lsp_open in [false, true] {
        for zeta2_active in [false, true] {
            assert_eq!(
                resolve_tab(TabArbitrationPolicy::ExplicitOnly, lsp_open, zeta2_active),
                TabOwner::EditorIndent
            );
        }
    }

    let resolver = KeybindingResolver::with_defaults();
    let flags = BTreeSet::new();
    for mode in [KeymapMode::Cua, KeymapMode::Vim, KeymapMode::Helix] {
        assert_eq!(
            resolver.resolve("Ctrl+Space", mode, &flags),
            Some("lsp.complete")
        );
    }
}

#[test]
fn cuj3_webgpu_failover_transitions_preserve_auth_and_manifest() {
    let no_gpu = WebGpuFailoverState::new(false);
    assert_eq!(no_gpu.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        no_gpu.fallback_reason,
        Some(WebGpuFallbackReason::NoNavigatorGpu)
    );
    assert!(no_gpu.session_auth_intact);
    assert!(no_gpu.manifest_intact);

    let mut init_fail = WebGpuFailoverState::default();
    assert_eq!(init_fail.backend, WebRenderBackend::WebGpu);
    init_fail.on_adapter_init_failed();
    assert_eq!(init_fail.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        init_fail.fallback_reason,
        Some(WebGpuFallbackReason::AdapterInitFailed)
    );
    assert!(!init_fail.on_device_lost(100));

    let mut lost_twice = WebGpuFailoverState::new(true);
    assert!(lost_twice.on_device_lost(WEB_GPU_REINIT_BUDGET_MS));
    assert_eq!(lost_twice.backend, WebRenderBackend::WebGpu);
    assert_eq!(lost_twice.loss_count, 1);
    assert!(!lost_twice.on_device_lost(500));
    assert_eq!(lost_twice.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        lost_twice.fallback_reason,
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );
    assert!(lost_twice.session_auth_intact);
    assert!(lost_twice.manifest_intact);

    let mut slow_reinit = WebGpuFailoverState::new(true);
    assert!(!slow_reinit.on_device_lost(WEB_GPU_REINIT_BUDGET_MS + 1));
    assert_eq!(slow_reinit.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        slow_reinit.fallback_reason,
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );

    let mut forced = WebGpuFailoverState::new(true);
    forced.force_canvas2d();
    assert_eq!(forced.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        forced.fallback_reason,
        Some(WebGpuFallbackReason::UserForced)
    );
    assert!(forced.session_auth_intact);
    assert!(forced.manifest_intact);
}

#[test]
fn ui_intent_mutating_classification_and_render_guard_paint_count() {
    assert!(UiIntent::MorphWorkspace.is_mutating());
    assert!(UiIntent::OpenOverlay(OverlayKind::Palette).is_mutating());
    assert!(UiIntent::SetDiffScope(DiffScopeMode::LastTurnOnly).is_mutating());
    assert!(UiIntent::SwitchKeymap(KeymapMode::Vim).is_mutating());
    assert!(UiIntent::ForceWebCanvas2d.is_mutating());

    assert!(!UiIntent::DismissTopOverlay.is_mutating());
    assert!(!UiIntent::TvNavigate(DpadDir::Right).is_mutating());
    assert!(!UiIntent::ReportGpuReset { now_sec: 10 }.is_mutating());

    let mut guard = DefaultRenderGuard::default();
    let editor = PaneId(1);
    let pty = PaneId(2);
    assert_eq!(guard.paint_count(editor), 0);
    assert_eq!(guard.paint_count(pty), 0);

    guard.record_paint(editor, PaneKind::Editor, 1024);
    assert_eq!(guard.paint_count(editor), 1);
    assert_eq!(guard.paint_count(pty), 0);

    guard.reset_counters();
    assert_eq!(guard.paint_count(editor), 0);
}

#[test]
fn adaptive_frame_pacer_enforces_four_tiers_and_zero_hz_dormant() {
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(true, true, true, true),
        PacingTier::Dormant0Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, true, true, true),
        PacingTier::TvWallboard2Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, true, true),
        PacingTier::Interactive120Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, false, true),
        PacingTier::BackgroundStream15Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, false, false),
        PacingTier::Dormant0Hz
    );

    assert_eq!(PacingTier::Interactive120Hz.target_hz(), 120);
    assert_eq!(PacingTier::BackgroundStream15Hz.target_hz(), 15);
    assert_eq!(PacingTier::TvWallboard2Hz.target_hz(), 2);
    assert_eq!(PacingTier::Dormant0Hz.target_hz(), 0);

    let mut pacer = AdaptiveFramePacer::new();
    assert!(!pacer.should_wake(0, PacingTier::Dormant0Hz));
    assert_eq!(pacer.wake_count, 0);

    assert!(pacer.should_wake(100, PacingTier::Interactive120Hz));
    assert!(!pacer.should_wake(5_000, PacingTier::Interactive120Hz));
    assert!(pacer.should_wake(8_500, PacingTier::Interactive120Hz));
    assert_eq!(pacer.wake_count, 2);

    pacer.reset();
    assert_eq!(pacer.wake_count, 0);
    assert!(pacer.should_wake(0, PacingTier::TvWallboard2Hz));
    assert!(!pacer.should_wake(499_999, PacingTier::TvWallboard2Hz));
    assert!(pacer.should_wake(500_000, PacingTier::TvWallboard2Hz));
}

#[test]
fn swarm_slash_parse_and_proposal_review_declassification_gate() {
    use srx_kit::{PlanProposalReviewModel, SwarmSlashCommand, parse_swarm_slash_command};
    use srx_proto::{
        ActionRisk, ContentDigest, DeclassificationReceipt, PlanItemId, PlanKind, PlanOp,
        PlanProposalBatch, PlanProposalEntry,
    };

    let env = parse_swarm_slash_command(
        "/hyperplan --dry-run --json --epic e-swarm --budget 500000 --max-rounds 3 plan auth",
        Some(("hp".to_owned(), "/hyperplan --dry-run".to_owned())),
    )
    .unwrap_or_else(|e| panic!("parse ok: {e}"))
    .unwrap_or_else(|| panic!("expected envelope"));
    assert_eq!(env.command, SwarmSlashCommand::Hyperplan);
    assert_eq!(env.rpc_kind, srx_proto::rpc_kind::PLAN_PROPOSE);
    assert!(env.args.dry_run);
    assert!(env.args.json);
    assert_eq!(env.args.epic.as_deref(), Some("e-swarm"));
    assert_eq!(env.args.budget_micro_usd, Some(500_000));
    assert_eq!(env.args.max_rounds, Some(3));
    assert_eq!(env.args.topic, "plan auth");

    let map_env = parse_swarm_slash_command("/map srx-kernel", None)
        .unwrap_or_else(|e| panic!("map parse ok: {e}"))
        .unwrap_or_else(|| panic!("expected map envelope"));
    assert_eq!(map_env.command, SwarmSlashCommand::Map);
    assert_eq!(map_env.rpc_kind, srx_proto::rpc_kind::INDEX_RANGE_START);

    assert!(parse_swarm_slash_command("/hyperplan --sandbox=Tier3WorktreeOnly x", None).is_err());

    let batch = PlanProposalBatch {
        entries: vec![
            PlanProposalEntry {
                expected_blake3: None,
                op: PlanOp::CreateTask {
                    id: PlanItemId([1u8; 16]),
                    key: "t-a".to_owned(),
                    kind: PlanKind::Task,
                    title: "A".to_owned(),
                    priority: None,
                    epic: None,
                    depends_on: vec![],
                    labels: vec![],
                    body_cas: None,
                },
            },
            PlanProposalEntry {
                expected_blake3: None,
                op: PlanOp::CreateTask {
                    id: PlanItemId([2u8; 16]),
                    key: "t-b".to_owned(),
                    kind: PlanKind::Task,
                    title: "B".to_owned(),
                    priority: None,
                    epic: None,
                    depends_on: vec![],
                    labels: vec![],
                    body_cas: None,
                },
            },
        ],
        tainted_sources: vec![ContentDigest([0xAA; 32])],
        bundle_blake3: ContentDigest([0xBB; 32]),
    };

    let mut review = PlanProposalReviewModel::new(
        batch.clone(),
        Some(("hp".to_owned(), "/hyperplan --dry-run".to_owned())),
    );
    assert!(review.requires_declassification());
    assert!(review.build_apply_request(None).is_err());
    let summary = review.render_diff_summary();
    assert!(summary.contains("tainted_sources=1"));
    assert!(summary.contains("Expanded alias: /hp -> /hyperplan --dry-run"));

    review.confirm_declassification(DeclassificationReceipt {
        receipt_id: [1u8; 16],
        source_digest: ContentDigest([0xAA; 32]),
        destination_scope: "plan/".to_owned(),
        action_risk: ActionRisk::LocalStateWrite,
        approved_by: "sarvex".to_owned(),
        expires_ns: 9_999_999_999,
        signature: [0x33; 64],
    });
    assert!(!review.requires_declassification());
    assert!(review.build_apply_request(None).is_ok());

    // Deselecting an entry forces caller to supply a recomputed batch with fresh bundle_blake3.
    assert!(!review.toggle_entry(1));
    assert_eq!(review.selected_entries().len(), 1);
    assert!(review.build_apply_request(None).is_err());
    let refreshed = PlanProposalBatch {
        entries: review.selected_entries(),
        ..batch
    };
    assert!(review.build_apply_request(Some(refreshed)).is_ok());
}

#[test]
fn ff135_ff136_work_loop_goal_council_and_preset_slash_commands() {
    use srx_kit::{SwarmSlashCommand, parse_swarm_slash_command};

    let work = parse_swarm_slash_command(
        "/work --epic e-auth --preset deep-audit --budget 800000",
        None,
    )
    .unwrap_or_else(|e| panic!("work parse: {e}"))
    .unwrap_or_else(|| panic!("expected work envelope"));
    assert_eq!(work.command, SwarmSlashCommand::Work);
    assert_eq!(work.rpc_kind, srx_proto::rpc_kind::SWARM_WORK_DISPATCH);
    assert_eq!(work.args.epic.as_deref(), Some("e-auth"));
    assert_eq!(work.args.preset.as_deref(), Some("deep-audit"));
    assert_eq!(work.args.budget_micro_usd, Some(800_000));

    let lp = parse_swarm_slash_command("/loop --verify \"cargo test -p srx-kernel\" fix dag", None)
        .unwrap_or_else(|e| panic!("loop parse: {e}"))
        .unwrap_or_else(|| panic!("expected loop envelope"));
    assert_eq!(lp.command, SwarmSlashCommand::Loop);
    assert_eq!(lp.rpc_kind, srx_proto::rpc_kind::SWARM_LOOP_START);
    assert_eq!(
        lp.args.verify_cmd.as_deref(),
        Some("cargo test -p srx-kernel")
    );
    assert_eq!(lp.args.topic, "fix dag");

    // /goal unifies into /loop.
    let goal = parse_swarm_slash_command("/goal --verify=cargo test", None)
        .unwrap_or_else(|e| panic!("goal parse: {e}"))
        .unwrap_or_else(|| panic!("expected goal envelope"));
    assert_eq!(goal.command, SwarmSlashCommand::Loop);
    assert_eq!(goal.args.verify_cmd.as_deref(), Some("cargo"));
    assert_eq!(goal.args.topic, "test");

    // Missing --verify rejected fail-closed on non-dry-run /loop and /goal.
    assert!(parse_swarm_slash_command("/loop fix dag", None).is_err());
    assert!(parse_swarm_slash_command("/goal fix dag", None).is_err());
    assert!(parse_swarm_slash_command("/loop --dry-run fix dag", None).is_ok());

    // --council flag parsed on /hyperplan.
    let council = parse_swarm_slash_command("/hyperplan --council --preset balanced auth", None)
        .unwrap_or_else(|e| panic!("council parse: {e}"))
        .unwrap_or_else(|| panic!("expected council envelope"));
    assert_eq!(council.command, SwarmSlashCommand::Hyperplan);
    assert!(council.args.council);
    assert_eq!(council.args.preset.as_deref(), Some("balanced"));
    assert_eq!(council.args.topic, "auth");

    // Unterminated quote rejected cleanly.
    assert!(parse_swarm_slash_command("/loop --verify \"cargo test", None).is_err());
}
