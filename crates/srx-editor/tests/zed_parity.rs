//! Clean-room Zed Editor parity tests for `srx-editor` (`FF-145`, `FF-149`, `FF-150`, `FF-156`).

use srx_editor::{
    CursorSelection, DefaultModalEngine, FoldIndex, KeymapMode, ModalEngine, ModalKey, MultiBuffer,
    MultiCursorState, ReplaceOptions, RopeBuffer, TextBuffer, TextEdit, UndoTree,
    WorkspaceSearchMatch, auto_close_pair, compute_auto_indent, find_matching_bracket,
    parse_and_expand_snippet, parse_modeline,
};
use srx_proto::{ByteOffset, CharOffset};
use std::collections::BTreeMap;

fn keys(seq: &str) -> Vec<ModalKey> {
    seq.chars()
        .map(|c| ModalKey::plain(c.to_string()))
        .collect()
}

#[test]
fn undo_tree_supports_coalescing_branching_and_saved_checkpoint() {
    let mut buf = RopeBuffer::from_str("hi");
    let mut tree = UndoTree::new();
    assert!(tree.is_at_saved_checkpoint());

    let c0 = MultiCursorState::new(CursorSelection::caret(CharOffset(2)));
    let c1 = MultiCursorState::new(CursorSelection::caret(CharOffset(3)));
    let c2 = MultiCursorState::new(CursorSelection::caret(CharOffset(4)));
    assert!(
        tree.apply_and_record(
            &mut buf,
            "type",
            vec![TextEdit {
                range: ByteOffset(2)..ByteOffset(2),
                replacement: "!".to_owned(),
            }],
            c0,
            c1.clone(),
            100,
            true,
        )
        .is_ok()
    );
    assert!(
        tree.apply_and_record(
            &mut buf,
            "type",
            vec![TextEdit {
                range: ByteOffset(3)..ByteOffset(3),
                replacement: "?".to_owned(),
            }],
            c1,
            c2,
            200,
            true,
        )
        .is_ok()
    );
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hi!?")
    );
    assert_eq!(tree.node_count(), 1, "contiguous typing should coalesce");

    tree.mark_saved();
    assert!(tree.is_at_saved_checkpoint());
    assert!(tree.undo(&mut buf).is_ok());
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hi")
    );
    assert!(!tree.is_at_saved_checkpoint());

    // Create alternate branch from root.
    let c_alt0 = MultiCursorState::new(CursorSelection::caret(CharOffset(2)));
    let c_alt1 = MultiCursorState::new(CursorSelection::caret(CharOffset(6)));
    assert!(
        tree.apply_and_record(
            &mut buf,
            "alt",
            vec![TextEdit {
                range: ByteOffset(2)..ByteOffset(2),
                replacement: " dev".to_owned(),
            }],
            c_alt0,
            c_alt1,
            2_000,
            false,
        )
        .is_ok()
    );
    assert_eq!(tree.children_of(None).len(), 2);
    assert!(tree.undo(&mut buf).is_ok());
    assert!(tree.switch_branch(0));
    assert!(tree.redo(&mut buf).is_ok());
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hi!?")
    );
    assert!(tree.is_at_saved_checkpoint());
}

#[test]
fn folding_brackets_auto_indent_and_pairs_work() {
    let src = "fn main() {\n    let x = 1;\n    let y = 2;\n}\nlet z = 3;\n";
    let buf = RopeBuffer::from_str(src);
    let mut folds = FoldIndex::new();
    folds.recompute(&buf);
    assert!(folds.is_fold_start(0));
    assert_eq!(folds.toggle_fold(0), Some(true));
    assert!(folds.is_line_hidden(1));
    assert!(folds.is_line_hidden(2));
    assert!(folds.is_line_hidden(3));
    assert!(!folds.is_line_hidden(4));
    assert_eq!(folds.visible_to_buffer_line(1, buf.len_lines()), Some(4));
    assert_eq!(folds.buffer_to_visible_line(4), Some(1));
    assert_eq!(folds.buffer_to_visible_line(2), None);

    let open_pos = src.find('{').unwrap_or(0);
    let close_pos = src.find('}').unwrap_or(0);
    assert_eq!(
        find_matching_bracket(&buf, ByteOffset(open_pos as u64)),
        Some(ByteOffset(close_pos as u64))
    );
    assert_eq!(
        find_matching_bracket(&buf, ByteOffset(close_pos as u64)),
        Some(ByteOffset(open_pos as u64))
    );
    assert_eq!(compute_auto_indent("  if ok {", 4, true), "      ");
    assert_eq!(compute_auto_indent("  let x = 1;", 4, true), "  ");
    assert_eq!(auto_close_pair('('), Some(')'));
    assert_eq!(auto_close_pair('{'), Some('}'));
    assert_eq!(auto_close_pair('x'), None);
}

#[test]
fn snippets_expand_mirrors_and_modelines_stay_passive() {
    let mut sn = parse_and_expand_snippet("fn ${1:name}($2) -> ${1} { $0 }");
    assert_eq!(sn.text, "fn name() -> name {  }");
    assert_eq!(sn.tabstops.len(), 3);
    assert!(sn.apply_active_edit("run_all"));
    assert_eq!(sn.text, "fn run_all() -> run_all {  }");
    assert_eq!(sn.next_tabstop().map(|t| t.index), Some(2));
    assert_eq!(sn.next_tabstop().map(|t| t.index), Some(0));

    let vim = parse_modeline(&[], &["// vim: set ts=2 sw=2 et ft=rust:"]);
    assert_eq!(vim.tab_size, Some(2));
    assert_eq!(vim.hard_tabs, Some(false));
    assert_eq!(vim.language.as_deref(), Some("rust"));

    let emacs = parse_modeline(
        &["# -*- mode: python; tab-width: 4; indent-tabs-mode: nil -*-"],
        &[],
    );
    assert_eq!(emacs.language.as_deref(), Some("python"));
    assert_eq!(emacs.tab_size, Some(4));
    assert_eq!(emacs.hard_tabs, Some(false));

    // Unsafe keys and oversized tab widths are ignored passively.
    let bad = parse_modeline(&["// vim: set ts=999 shell=/bin/sh:"], &[]);
    assert_eq!(bad.tab_size, None);
    assert_eq!(bad.language, None);
}

#[test]
fn multibuffer_routes_edits_and_preserves_case_on_replace_all() {
    let mut files = BTreeMap::new();
    files.insert("a.rs".to_owned(), "let foo = 1;\nlet Foo = 2;\n".to_owned());
    files.insert("b.rs".to_owned(), "const FOO: i32 = 3;\n".to_owned());
    let matches = vec![
        WorkspaceSearchMatch {
            rel_path: "a.rs".to_owned(),
            line: 1,
            range: ByteOffset(4)..ByteOffset(7),
            preview: "let foo = 1;".to_owned(),
        },
        WorkspaceSearchMatch {
            rel_path: "b.rs".to_owned(),
            line: 1,
            range: ByteOffset(6)..ByteOffset(9),
            preview: "const FOO: i32 = 3;".to_owned(),
        },
    ];
    let mut mb = MultiBuffer::build_from_search_matches(&matches, &files, 1);
    assert_eq!(mb.excerpts().len(), 2);
    assert_eq!(mb.virtual_line_text(0).as_deref(), Some("let foo = 1;\n"));
    let report = mb
        .replace_all_in_multibuffer(
            "foo",
            "bar",
            ReplaceOptions {
                case_sensitive: false,
                whole_word: true,
                preserve_case: true,
            },
        )
        .unwrap_or_default();
    assert_eq!(report.replacements, 3);
    assert_eq!(report.buffers_modified, 2);
    let a_id = mb.buffer_id_for_path("a.rs");
    let a_text = a_id
        .and_then(|id| mb.buffer(id))
        .and_then(|b| b.slice_utf8(ByteOffset(0)..b.len_bytes()).ok());
    assert_eq!(a_text.as_deref(), Some("let bar = 1;\nlet Bar = 2;\n"));
    let b_id = mb.buffer_id_for_path("b.rs");
    let b_text = b_id
        .and_then(|id| mb.buffer(id))
        .and_then(|b| b.slice_utf8(ByteOffset(0)..b.len_bytes()).ok());
    assert_eq!(b_text.as_deref(), Some("const BAR: i32 = 3;\n"));

    // Editing through virtual line updates the backing buffer directly.
    assert!(mb.edit_at_multi_line(0, 4, 7, "baz").unwrap_or(false));
    assert_eq!(mb.virtual_line_text(0).as_deref(), Some("let baz = 1;\n"));
}

#[test]
fn vim_engine_executes_motions_operators_text_objects_marks_macros_and_ex() {
    let mut buf = RopeBuffer::from_str("hello \"world\"\nsecond line\n");
    let mut cursors = MultiCursorState::new(CursorSelection::caret(CharOffset(0)));
    let mut history = UndoTree::new();
    let mut eng = DefaultModalEngine::new();
    eng.set_mode(KeymapMode::Vim);

    // Move to quote and delete inside quotes: f"di"
    eng.feed_keys(&keys("f\"di\""), &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hello \"\"\nsecond line\n")
    );
    assert_eq!(eng.register('"').map(|r| r.text.as_str()), Some("world"));

    // Set mark 'a', undo, jump back, run :%s/second/updated/g
    eng.feed_keys(&keys("ma"), &mut buf, &mut cursors, &mut history);
    assert!(eng.mark('a').is_some());
    eng.feed_keys(&keys("u"), &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hello \"world\"\nsecond line\n")
    );

    let mut ex_keys = keys(":%s/second/updated/g");
    ex_keys.push(ModalKey::plain("Enter"));
    eng.feed_keys(&ex_keys, &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hello \"world\"\nupdated line\n")
    );

    // Record macro `qa` to delete a char and replay `@a`.
    eng.feed_keys(&keys("ggqaxq@a"), &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("llo \"world\"\nupdated line\n")
    );
}

#[test]
fn helix_engine_selection_first_delete_and_match_bracket() {
    let mut buf = RopeBuffer::from_str("fn f(abc) {}\nline two\n");
    let mut cursors = MultiCursorState::new(CursorSelection::caret(CharOffset(6)));
    let mut history = UndoTree::new();
    let mut eng = DefaultModalEngine::new();
    eng.set_mode(KeymapMode::Helix);

    // Select inside parens and delete: mi(d
    eng.feed_keys(&keys("mi(d"), &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("fn f() {}\nline two\n")
    );
    // Select full line with `x` and delete with `d`.
    eng.feed_keys(&keys("xd"), &mut buf, &mut cursors, &mut history);
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("line two\n")
    );
}
