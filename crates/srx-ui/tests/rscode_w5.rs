use srx_editor::{ByteOffset, MergeResolution, SnippetContext, TextBuffer, WrapMode};
use srx_icons::theme::ThemeId;
use srx_kit::{
    BottomPanelTab, BreadcrumbItem, BreadcrumbKind, EditorGroupId, PartRegion, QuickAccessPrefix,
    QuickPickItem, SplitAxis, SurfaceError,
};
use srx_ui::{
    DesktopShell, DiffViewLayout, HeadlessDesktopBackend, IdeAction, LspOverlayCompletion,
    LspOverlayDiagnostic, QuickDiffMark, ScmGraphCommit, TimelineEntry, TimelineSource,
};
use std::time::Instant;

#[test]
fn ide_workbench_grid_lsp_scm_timeline_and_zero_extra_redraws() {
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::SharbhDark,
    );

    // Open file in group 1 — only MainStage repaints.
    let r1 = shell
        .dispatch_ide_action(IdeAction::OpenFile {
            group_id: EditorGroupId(1),
            path: "src/main.rs".to_owned(),
            title: "main.rs".to_owned(),
            content: "fn main() {\n    let alpha = 1;\n    let Alpha = 2;\n}\n".to_owned(),
            preview: true,
        })
        .unwrap_or_else(|e| panic!("open: {e}"));
    assert!(r1.was_painted(PartRegion::MainStage));
    assert_eq!(r1.painted_count, 1);

    // Split, pin, breadcrumbs, Zen Mode, named layout.
    shell
        .dispatch_ide_action(IdeAction::SplitGroup {
            axis: SplitAxis::Vertical,
        })
        .unwrap_or_else(|e| panic!("split: {e}"));
    assert_eq!(shell.ide().grid.groups().len(), 2);

    shell
        .dispatch_ide_action(IdeAction::SetBreadcrumbs {
            items: vec![BreadcrumbItem {
                label: "main".to_owned(),
                kind: BreadcrumbKind::Symbol,
                target: "src/main.rs:1".to_owned(),
            }],
        })
        .unwrap_or_else(|e| panic!("breadcrumbs: {e}"));
    shell
        .dispatch_ide_action(IdeAction::SetSecondarySideBar { visible: true })
        .unwrap_or_else(|e| panic!("secondary: {e}"));
    shell
        .dispatch_ide_action(IdeAction::SetBottomPanel {
            visible: true,
            tab: BottomPanelTab::Problems,
        })
        .unwrap_or_else(|e| panic!("bottom: {e}"));
    shell
        .dispatch_ide_action(IdeAction::SaveNamedLayout {
            name: "coding".to_owned(),
        })
        .unwrap_or_else(|e| panic!("save layout: {e}"));
    shell
        .dispatch_ide_action(IdeAction::ToggleZenMode)
        .unwrap_or_else(|e| panic!("enter zen: {e}"));
    assert!(!shell.ide().secondary_sidebar.visible);
    assert!(!shell.ide().bottom_panel.visible);
    shell
        .dispatch_ide_action(IdeAction::ToggleZenMode)
        .unwrap_or_else(|e| panic!("exit zen: {e}"));
    assert!(shell.ide().secondary_sidebar.visible);
    assert!(shell.ide().bottom_panel.visible);

    // QuickInput palette prefix routing.
    shell.ide_mut().quick_input.set_items(vec![QuickPickItem {
        id: "cmd.build".to_owned(),
        label: "Tasks: Run Build".to_owned(),
        description: None,
        detail: None,
        prefix: QuickAccessPrefix::Command,
        pinned: false,
        selected: false,
    }]);
    let rp = shell
        .dispatch_ide_action(IdeAction::SetPaletteQuery {
            query: ">build".to_owned(),
        })
        .unwrap_or_else(|e| panic!("palette: {e}"));
    assert!(rp.was_painted(PartRegion::TopBar));
    assert_eq!(rp.painted_count, 1);
    assert_eq!(
        shell.ide().quick_input.active_item().map(|i| i.id.as_str()),
        Some("cmd.build")
    );

    // Find/replace (preserve-case), undo/redo, folding, brackets, wrap, sticky scroll, minimap, snippets, unicode scan.
    shell
        .dispatch_ide_action(IdeAction::BufferFind {
            path: "src/main.rs".to_owned(),
            query: "alpha".to_owned(),
            case_sensitive: false,
            whole_word: true,
        })
        .unwrap_or_else(|e| panic!("find: {e}"));
    assert_eq!(shell.ide().buffers["src/main.rs"].find_matches.len(), 2);
    shell
        .dispatch_ide_action(IdeAction::BufferReplaceAll {
            path: "src/main.rs".to_owned(),
            replacement: "beta".to_owned(),
            preserve_case: true,
        })
        .unwrap_or_else(|e| panic!("replace all: {e}"));
    let after = {
        let buf = &shell.ide().buffers["src/main.rs"].buffer;
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .unwrap_or_default()
    };
    assert!(after.contains("let beta = 1;"));
    assert!(after.contains("let Beta = 2;"));
    assert_eq!(
        shell.ide().buffers["src/main.rs"].quick_diff.mark_at(2),
        Some(QuickDiffMark::Modified)
    );
    shell
        .dispatch_ide_action(IdeAction::BufferUndo {
            path: "src/main.rs".to_owned(),
        })
        .unwrap_or_else(|e| panic!("undo: {e}"));
    assert!({
        let buf = &shell.ide().buffers["src/main.rs"].buffer;
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .unwrap_or_default()
            .contains("alpha")
    });
    shell
        .dispatch_ide_action(IdeAction::BufferRedo {
            path: "src/main.rs".to_owned(),
        })
        .unwrap_or_else(|e| panic!("redo: {e}"));

    {
        let buf = shell
            .ide_mut()
            .buffers
            .get_mut("src/main.rs")
            .unwrap_or_else(|| panic!("missing buf"));
        buf.wrap_mode = WrapMode::BoundedColumns(12);
        assert!(!buf.bracket_spans().is_empty());
        assert!(buf.match_bracket(ByteOffset(10)).is_some());
        assert!(!buf.wrapped_line(1).is_empty());
        assert!(!buf.minimap_slice(0, 4).is_empty());
        let _ = buf.sticky_headers(2);
        let snip = buf.start_snippet("fn ${1:name}() {}", &SnippetContext::default());
        assert!(snip.current_tabstop().is_some());
        assert!(buf.scan_suspicious(16).is_empty());
        let _ = buf.record_snapshot("before-restore");
    }

    // 3-way merge.
    shell
        .dispatch_ide_action(IdeAction::OpenThreeWayMerge {
            path: "src/main.rs".to_owned(),
            base: "a\nb\nc\n".to_owned(),
            ours: "a\nb-ours\nc\n".to_owned(),
            theirs: "a\nb-theirs\nc\n".to_owned(),
        })
        .unwrap_or_else(|e| panic!("merge open: {e}"));
    assert_eq!(
        shell.ide().buffers["src/main.rs"]
            .merge_doc
            .as_ref()
            .map(|d| d.unresolved_count()),
        Some(1)
    );
    shell
        .dispatch_ide_action(IdeAction::ResolveMergeConflict {
            path: "src/main.rs".to_owned(),
            conflict_id: 1,
            resolution: MergeResolution::Ours,
        })
        .unwrap_or_else(|e| panic!("merge resolve: {e}"));
    assert_eq!(
        shell.ide().buffers["src/main.rs"]
            .merge_doc
            .as_ref()
            .map(|d| d.unresolved_count()),
        Some(0)
    );

    // LSP overlay + completions.
    shell
        .dispatch_ide_action(IdeAction::UpdateLspDiagnostics {
            items: vec![LspOverlayDiagnostic {
                path: "src/main.rs".to_owned(),
                line: 2,
                character: 4,
                severity: 1,
                code: Some("E0425".to_owned()),
                message: "cannot find value".to_owned(),
            }],
        })
        .unwrap_or_else(|e| panic!("diags: {e}"));
    assert_eq!(shell.ide().lsp_overlay.diagnostics.len(), 1);
    shell
        .ide_mut()
        .lsp_overlay
        .set_completions(vec![LspOverlayCompletion {
            label: "println!".to_owned(),
            insert_text: "println!(\"{}\")".to_owned(),
            detail: Some("macro".to_owned()),
        }]);
    assert_eq!(
        shell
            .ide_mut()
            .lsp_overlay
            .accept_completion()
            .map(|c| c.label),
        Some("println!".to_owned())
    );

    // Multi-diff toggle, SCM graph lanes, and Timeline restore.
    shell
        .dispatch_ide_action(IdeAction::ToggleMultiDiff)
        .unwrap_or_else(|e| panic!("multi diff: {e}"));
    assert_eq!(shell.ide().multi_diff.layout, DiffViewLayout::MultiFile);

    shell
        .dispatch_ide_action(IdeAction::UpdateScmGraph {
            commits: vec![
                ScmGraphCommit {
                    oid: "c2".to_owned(),
                    short_message: "feat: child".to_owned(),
                    author: "dev".to_owned(),
                    parents: vec!["c1".to_owned()],
                    refs: vec!["main".to_owned()],
                    lane: 0,
                },
                ScmGraphCommit {
                    oid: "c1".to_owned(),
                    short_message: "init".to_owned(),
                    author: "dev".to_owned(),
                    parents: Vec::new(),
                    refs: Vec::new(),
                    lane: 0,
                },
            ],
        })
        .unwrap_or_else(|e| panic!("scm graph: {e}"));
    assert_eq!(shell.ide().scm_graph.visible_commits().len(), 2);

    let local_hist = shell.ide().buffers["src/main.rs"].local_history.clone();
    shell.ide_mut().timeline.rebuild(
        vec![TimelineEntry {
            id: "git:c1".to_owned(),
            source: TimelineSource::GitCommit,
            label: "init".to_owned(),
            content: "fn main() {}\n".to_owned(),
        }],
        &local_hist,
    );
    shell
        .dispatch_ide_action(IdeAction::RestoreTimelineEntry {
            path: "src/main.rs".to_owned(),
            entry_id: "git:c1".to_owned(),
        })
        .unwrap_or_else(|e| panic!("restore: {e}"));
    assert_eq!(
        {
            let buf = &shell.ide().buffers["src/main.rs"].buffer;
            buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
                .unwrap_or_default()
        },
        "fn main() {}\n"
    );
}

#[test]
fn kiosk_tv_denies_mutating_ide_actions_and_ver_surf_55_latency() {
    let mut kiosk = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        true,
        ThemeId::SharbhDark,
    );
    let err = kiosk.dispatch_ide_action(IdeAction::OpenFile {
        group_id: EditorGroupId(1),
        path: "src/lib.rs".to_owned(),
        title: "lib.rs".to_owned(),
        content: "pub fn x() {}\n".to_owned(),
        preview: false,
    });
    assert!(matches!(err, Err(SurfaceError::TvKioskReadOnly)));

    // VER-SURF-55 smoke timing on a 50k-line buffer.
    let mut large = String::with_capacity(50_000 * 24);
    for i in 0..50_000u32 {
        large.push_str("let v = ");
        large.push_str(&i.to_string());
        large.push_str(";\n");
    }
    let mut session = srx_ui::IdeBufferSession::new("large.rs", &large);

    let t_scroll = Instant::now();
    let _ = session.minimap_slice(25_000, 120);
    let scroll_ms = t_scroll.elapsed().as_millis();
    assert!(scroll_ms < 250, "scroll slice took {scroll_ms}ms");

    let t_type = Instant::now();
    session
        .apply_edit(ByteOffset(0), ByteOffset(0), "// top\n", None)
        .unwrap_or_else(|e| panic!("edit: {e}"));
    let type_ms = t_type.elapsed().as_millis();
    assert!(type_ms < 500, "typing edit took {type_ms}ms");
}
