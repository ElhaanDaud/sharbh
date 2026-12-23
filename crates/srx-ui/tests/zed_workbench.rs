//! Wave 1 Zed Editor parity tests for `srx-ui` (`FF-145`..`FF-150`, `FF-156`).

use srx_editor::{KeymapMode, ModalKey, TextBuffer};
use srx_kit::{DockPanelKind, DockSide, PaneSplitAxis, SurfaceError};
use srx_proto::ByteOffset;
use srx_ui::{EditorDocument, WorkspaceWorkbenchState};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn editor_document_typing_indent_folds_undo_redo_and_vim_mode() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("srx-ui-zed-{nanos}"));
    let _ = fs::create_dir_all(&tmp);
    let file = tmp.join("main.rs");
    let _ = fs::write(&file, "fn main() {\n    let x = 1;\n}\n");

    let mut doc = match EditorDocument::open_confined(&tmp, "main.rs") {
        Ok(d) => d,
        Err(e) => panic!("open_confined failed: {e}"),
    };
    assert_eq!(doc.breadcrumbs(), vec!["main.rs".to_owned()]);
    assert!(doc.folds.is_fold_start(0));
    assert_eq!(doc.toggle_fold_at_cursor(), Some(true));
    assert_eq!(doc.visible_lines_with_folds(0, 10).len(), 2);
    doc.unfold_all();
    assert_eq!(doc.visible_lines_with_folds(0, 10).len(), 4);

    // Kiosk TV stays strictly read-only.
    assert!(matches!(
        doc.insert_text_at_cursor("x", true),
        Err(SurfaceError::TvKioskReadOnly)
    ));
    assert!(matches!(doc.undo(true), Err(SurfaceError::TvKioskReadOnly)));

    // Normal insert + undo/redo roundtrip.
    assert!(doc.insert_text_at_cursor("// hi\n", false).is_ok());
    assert!(doc.dirty);
    assert_eq!(doc.undo(false).ok(), Some(true));
    assert!(!doc.dirty);
    assert_eq!(doc.redo(false).ok(), Some(true));
    assert!(doc.dirty);

    // Vim modal execution inside EditorDocument.
    doc.set_keymap_mode(KeymapMode::Vim);
    assert!(doc.apply_modal_key(&ModalKey::plain("g"), false).is_ok());
    assert!(doc.apply_modal_key(&ModalKey::plain("g"), false).is_ok());
    assert!(doc.apply_modal_key(&ModalKey::plain("d"), false).is_ok());
    assert!(doc.apply_modal_key(&ModalKey::plain("d"), false).is_ok());
    let text = doc
        .buffer
        .slice_utf8(ByteOffset(0)..doc.buffer.len_bytes())
        .unwrap_or_default();
    assert!(text.starts_with("fn main()"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn workbench_splits_palette_outline_and_multibuffer_replace() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("srx-ui-ws-{nanos}"));
    let _ = fs::create_dir_all(&tmp);
    let _ = fs::write(tmp.join("a.rs"), "pub fn alpha() {}\nlet foo = 1;\n");
    let _ = fs::write(tmp.join("b.rs"), "let Foo = 2;\n");

    let mut ws = WorkspaceWorkbenchState::new(Some(tmp.clone()));
    assert!(ws.open_file("a.rs").is_ok());
    assert_eq!(ws.outline_symbols_active().len(), 1);
    assert!(ws.splits.split_pane(PaneSplitAxis::Horizontal).is_some());
    assert_eq!(ws.splits.root.pane_count(), 2);
    ws.splits
        .toggle_dock(DockSide::Bottom, Some(DockPanelKind::Diagnostics));
    assert!(ws.splits.bottom_dock.open);

    ws.workspace_search_query = "foo".to_owned();
    assert!(ws.search_workspace().is_ok());
    assert_eq!(ws.build_multibuffer_from_search(), 2);
    let report = ws.replace_all_in_project("bar", false).unwrap_or_default();
    assert_eq!(report.replacements, 2);
    assert_eq!(report.buffers_modified, 2);

    assert!(matches!(
        ws.replace_all_in_project("baz", true),
        Err(SurfaceError::TvKioskReadOnly)
    ));

    let _ = fs::remove_dir_all(&tmp);
}
