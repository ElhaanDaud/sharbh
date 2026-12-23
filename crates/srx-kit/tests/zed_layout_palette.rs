//! Tests for `srx-kit` split-pane workspace layout, tabs, MRU switcher, docks, and Command Palette.

use srx_kit::{
    ActionEntry, CommandPalette, ContextKeyExpr, DEFAULT_PALETTE_LIMIT, DockPanelKind, DockSide,
    PaneSplitAxis, WorkspaceSplitState,
};
use std::collections::BTreeSet;

#[test]
fn split_tree_tabs_mru_pin_zoom_and_docks() {
    let mut ws = WorkspaceSplitState::new();
    let t1 = ws.open_tab("src/a.rs", "a.rs", true, false);
    // Opening a second preview tab replaces the first preview tab.
    let t2 = ws.open_tab("src/b.rs", "b.rs", true, false);
    assert_ne!(t1, t2);
    assert_eq!(ws.focused_pane().map(|p| p.tabs.len()), Some(1));

    // Promote and open another permanent tab.
    if let Some(p) = ws.focused_pane_mut() {
        p.promote_active_preview();
    }
    let t3 = ws.open_tab("src/c.rs", "c.rs", false, false);
    assert_eq!(ws.focused_pane().map(|p| p.tabs.len()), Some(2));
    assert_eq!(
        ws.focused_pane().and_then(|p| p.active()).map(|t| t.id),
        Some(t3)
    );

    // MRU switcher toggles back to b.rs.
    let mru = ws.focused_pane_mut().and_then(|p| p.switch_mru());
    assert_eq!(mru, Some(t2));

    // Pin promotes tab and protects against preview replacement.
    assert!(ws.focused_pane_mut().is_some_and(|p| p.toggle_pin(t2)));

    // Split right creates a second pane carrying active tab.
    let p2 = ws.split_pane(PaneSplitAxis::Horizontal);
    assert!(p2.is_some());
    assert_eq!(ws.root.pane_count(), 2);
    assert_eq!(ws.toggle_zoom(), p2);
    assert_eq!(ws.toggle_zoom(), None);
    assert!(ws.resize_split(ws.focused_pane_id, 6_000));
    if let Some(id) = p2 {
        assert!(ws.close_pane(id));
    }
    assert_eq!(ws.root.pane_count(), 1);

    // Dock toggles.
    assert!(!ws.bottom_dock.open);
    ws.toggle_dock(DockSide::Bottom, Some(DockPanelKind::Diagnostics));
    assert!(ws.bottom_dock.open);
    assert_eq!(ws.bottom_dock.active_panel, DockPanelKind::Diagnostics);
    ws.toggle_dock(DockSide::Bottom, Some(DockPanelKind::Diagnostics));
    assert!(!ws.bottom_dock.open);
}

#[test]
fn command_palette_ranks_fuzzy_and_filters_context_keys() {
    let mut palette = CommandPalette::new();
    palette.register(ActionEntry {
        id: "debug: step over",
        title: "Step Over",
        category: "Debug",
        keybinding: Some("F10"),
        when: Some(ContextKeyExpr::Flag("debugging".to_owned())),
    });

    let empty_flags = BTreeSet::new();
    assert!(
        palette
            .search("step over", &empty_flags, DEFAULT_PALETTE_LIMIT)
            .is_empty()
    );

    let mut debug_flags = BTreeSet::new();
    debug_flags.insert("debugging".to_owned());
    let hits = palette.search("step over", &debug_flags, DEFAULT_PALETTE_LIMIT);
    assert_eq!(hits.first().map(|(a, _)| a.id), Some("debug: step over"));

    palette.open_palette();
    palette.query = "split right".to_owned();
    assert_eq!(
        palette.selected_action_id(&empty_flags),
        Some("workspace: split right")
    );
    palette.close();
    assert!(!palette.open);
}
