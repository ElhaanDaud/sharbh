//! Integration tests for RSCode Wave 1 editor core parity (`FF-046`, `FF-145`, `FF-146`).

use srx_editor::{
    AutoSavePolicy, BracketKind, BufferError, BufferFindOptions, ByteOffset, CharOffset,
    CursorSelection, FenwickHeightIndex, FoldKind, FoldRange, FoldState, HeightIndex,
    LocalHistoryRing, MergeResolution, MultiCursorState, ReadOnlyGuard, RopeBuffer,
    SaveConflictStatus, SnippetContext, SnippetSession, SuspiciousCharKind, TextBuffer, TextEdit,
    UndoRedoStack, build_replace_edits, compute_bracket_colorization, compute_indent_folds,
    compute_minimap_slice, compute_sticky_headers, compute_three_way_merge, compute_wrapped_lines,
    detect_save_conflict, expand_snippet, find_in_buffer, match_bracket_at, preserve_case_replace,
    scan_suspicious_chars,
};

fn full_text(buf: &RopeBuffer) -> String {
    buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
        .unwrap_or_default()
}

#[test]
fn undo_redo_single_and_multi_edit_roundtrip() {
    let mut buf = RopeBuffer::from_str("aa bb cc");
    let mut stack = UndoRedoStack::new(buf.rev());
    let c0 = MultiCursorState::new(CursorSelection::caret(CharOffset(0)));
    let c1 = MultiCursorState::new(CursorSelection::caret(CharOffset(4)));

    let r1 = stack
        .apply_and_record(
            &mut buf,
            &[
                TextEdit {
                    range: ByteOffset(0)..ByteOffset(2),
                    replacement: "XXXX".to_owned(),
                },
                TextEdit {
                    range: ByteOffset(6)..ByteOffset(8),
                    replacement: "Z".to_owned(),
                },
            ],
            c0.clone(),
            c1.clone(),
            Some("multi".to_owned()),
        )
        .unwrap_or_else(|e| panic!("apply failed: {e}"));
    assert_eq!(full_text(&buf), "XXXX bb Z");
    assert!(stack.is_dirty(r1));
    assert_eq!(stack.undo_len(), 1);
    assert_eq!(stack.redo_len(), 0);

    let restored = stack
        .undo(&mut buf)
        .unwrap_or_else(|e| panic!("undo failed: {e}"));
    assert_eq!(restored, Some(c0));
    assert_eq!(full_text(&buf), "aa bb cc");
    assert_eq!(stack.undo_len(), 0);
    assert_eq!(stack.redo_len(), 1);

    let redone = stack
        .redo(&mut buf)
        .unwrap_or_else(|e| panic!("redo failed: {e}"));
    assert_eq!(redone, Some(c1));
    assert_eq!(full_text(&buf), "XXXX bb Z");

    stack.mark_saved(buf.rev());
    assert!(!stack.is_dirty(buf.rev()));
}

#[test]
fn undo_stack_respects_limits_and_read_only_guard() {
    let mut buf = RopeBuffer::from_str("0123456789");
    let mut stack = UndoRedoStack::with_limits(buf.rev(), 2, 1024);
    let c = MultiCursorState::new(CursorSelection::caret(CharOffset(0)));

    for ch in ["a", "b", "c"] {
        let _ = stack.apply_and_record(
            &mut buf,
            &[TextEdit {
                range: ByteOffset(0)..ByteOffset(0),
                replacement: ch.to_owned(),
            }],
            c.clone(),
            c.clone(),
            None,
        );
    }
    assert_eq!(stack.undo_len(), 2);

    let guard = ReadOnlyGuard::locked_with_reason("generated file");
    assert_eq!(guard.check_writable(), Err(BufferError::ReadOnlyBuffer));
    buf.set_read_only(true);
    assert_eq!(
        stack.apply_and_record(
            &mut buf,
            &[TextEdit {
                range: ByteOffset(0)..ByteOffset(1),
                replacement: "x".to_owned(),
            }],
            c.clone(),
            c,
            None,
        ),
        Err(BufferError::ReadOnlyBuffer)
    );
    assert_eq!(AutoSavePolicy::default(), AutoSavePolicy::Off);
}

#[test]
fn save_conflict_and_local_history_ring_work() {
    let base = b"hello\nworld\n";
    let digest = *blake3::hash(base).as_bytes();
    assert_eq!(
        detect_save_conflict(&digest, base),
        SaveConflictStatus::Clean
    );
    assert!(matches!(
        detect_save_conflict(&digest, b"hello\nchanged\n"),
        SaveConflictStatus::ModifiedOnDisk { .. }
    ));

    let mut ring = LocalHistoryRing::with_limits(2, 128);
    let id1 = ring.record_snapshot(srx_editor::BufferRev(1), "s1", "a\nb\n");
    assert!(id1.is_some());
    // Duplicate content is deduplicated.
    assert_eq!(
        ring.record_snapshot(srx_editor::BufferRev(2), "dup", "a\nb\n"),
        None
    );
    let id2 = ring.record_snapshot(srx_editor::BufferRev(3), "s2", "a\nc\n");
    let id3 = ring.record_snapshot(srx_editor::BufferRev(4), "s3", "a\nd\n");
    assert!(id2.is_some() && id3.is_some());
    assert_eq!(ring.len(), 2);
    assert!(ring.get(id1.unwrap_or(0)).is_none());
    let diff = ring
        .diff_against_current(id2.unwrap_or(0), "a\ne\n")
        .unwrap_or_else(|| panic!("expected diff"));
    assert_eq!(diff.added_lines, 1);
    assert_eq!(diff.deleted_lines, 1);
}

#[test]
fn find_replace_preserve_case_and_atomic_undo() {
    let mut buf = RopeBuffer::from_str("foo Foo FOO foobar\nfoo");
    let matches = find_in_buffer(
        &buf,
        &BufferFindOptions {
            query: "foo".to_owned(),
            case_sensitive: false,
            whole_word: true,
            selection_only: None,
            max_matches: 100,
        },
    );
    assert_eq!(matches.len(), 4);
    assert_eq!(preserve_case_replace("FOO", "bar"), "BAR");
    assert_eq!(preserve_case_replace("Foo", "bar"), "Bar");
    assert_eq!(preserve_case_replace("foo", "BAR"), "bar");

    let edits = build_replace_edits(&buf, &matches, "bar", true);
    let mut stack = UndoRedoStack::new(buf.rev());
    let c = MultiCursorState::new(CursorSelection::caret(CharOffset(0)));
    let _ = stack
        .apply_and_record(
            &mut buf,
            &edits,
            c.clone(),
            c,
            Some("replace-all".to_owned()),
        )
        .unwrap_or_else(|e| panic!("replace failed: {e}"));
    assert_eq!(full_text(&buf), "bar Bar BAR foobar\nbar");

    let _ = stack.undo(&mut buf);
    assert_eq!(full_text(&buf), "foo Foo FOO foobar\nfoo");
}

#[test]
fn folding_and_height_index_sync() {
    let src = "fn main() {\n    if true {\n        work();\n    }\n    done();\n}\n";
    let buf = RopeBuffer::from_str(src);
    let folds = compute_indent_folds(&buf, 4);
    assert!(
        folds
            .iter()
            .any(|f| f.start_line == 0 && f.kind == FoldKind::Indent)
    );
    assert!(folds.iter().any(|f| f.start_line == 1));

    let mut state = FoldState::new();
    state.set_ranges(folds.clone());
    assert!(state.collapse(1));
    assert!(state.is_line_hidden(2));
    assert!(!state.is_line_hidden(1));
    assert!(!state.is_line_hidden(3));

    let mut heights = FenwickHeightIndex::new(6, 20);
    state.sync_height_index(&mut heights, 6, 20);
    assert_eq!(heights.line_to_y(3), 40);
    assert_eq!(state.visible_line_count(6), 5);

    let custom = FoldRange {
        start_line: 0,
        end_line: 5,
        kind: FoldKind::Provider,
    };
    state.set_ranges(folds.into_iter().chain(std::iter::once(custom)));
    let headers = compute_sticky_headers(&buf, &state.ranges(), 2, 5);
    assert_eq!(headers.len(), 2);
    assert_eq!(headers[0].line, 0);
    assert_eq!(headers[1].line, 1);

    let mm = compute_minimap_slice(&buf, 0, 3);
    assert_eq!(mm.len(), 3);
    assert_eq!(mm[0].indent_cols, 0);
    assert_eq!(mm[1].indent_cols, 4);
    assert_eq!(mm[2].indent_cols, 8);
}

#[test]
fn brackets_skip_strings_and_comments_and_match_pairs() {
    let src = "let s = \"([{\"; // )\nfn f(a: [i32; 1]) { g(); }\n";
    let spans = compute_bracket_colorization(src);
    assert!(spans.iter().all(|s| !s.unmatched));

    let paren_idx = src.find("(a:").unwrap_or(0);
    let m = match_bracket_at(src, ByteOffset(paren_idx as u64))
        .unwrap_or_else(|| panic!("expected bracket match"));
    assert_eq!(m.kind, BracketKind::Paren);
    assert_eq!(m.open, ByteOffset(paren_idx as u64));
    assert_eq!(src.as_bytes()[m.close.0 as usize], b')');
}

#[test]
fn word_wrap_is_grapheme_safe_and_makes_progress() {
    let line = "ab cd e\u{0301}fghij\n";
    let segs = compute_wrapped_lines(line, 0, ByteOffset(0), 5);
    assert!(segs.len() >= 2);
    for seg in &segs {
        let s = seg.byte_start.0 as usize;
        let e = seg.byte_end.0 as usize;
        assert!(line.is_char_boundary(s) && line.is_char_boundary(e));
        assert!(e >= s);
    }

    let tight = compute_wrapped_lines("a\u{0301}b", 0, ByteOffset(0), 1);
    assert_eq!(tight.len(), 2);
    assert_eq!(
        &"a\u{0301}b"[tight[0].byte_start.0 as usize..tight[0].byte_end.0 as usize],
        "a\u{0301}"
    );
}

#[test]
fn snippet_expansion_tabstops_and_suspicious_chars() {
    let ctx = SnippetContext {
        filename: Some("main.rs".to_owned()),
        clipboard: Some("clip".to_owned()),
        selected_text: Some("sel".to_owned()),
    };
    let expanded = expand_snippet(
        "fn ${1:name}() -> $TM_FILENAME { /* $1 $CLIPBOARD $TM_SELECTED_TEXT \\$0 */ $0 }",
        ByteOffset(10),
        &ctx,
    );
    assert_eq!(
        expanded.text,
        "fn name() -> main.rs { /*  clip sel $0 */  }"
    );
    assert_eq!(expanded.tabstops.len(), 1);
    assert_eq!(expanded.tabstops[0].ranges.len(), 2);

    let mut session = SnippetSession::from_expanded(expanded);
    assert_eq!(session.current_tabstop().map(|t| t.index), Some(1));
    assert!(session.next_tabstop().is_none());
    assert!(session.is_finished());
    assert_eq!(session.prev_tabstop().map(|t| t.index), Some(1));

    let bad = "ok\u{202E}bidi\u{200B}zw\u{2028}ls\u{0007}bel\u{FEFF}bom";
    let found = scan_suspicious_chars(bad, 10);
    assert_eq!(found.len(), 5);
    assert_eq!(found[0].kind, SuspiciousCharKind::BidiOverride);
    assert_eq!(found[1].kind, SuspiciousCharKind::ZeroWidthInvisible);
    assert_eq!(found[2].kind, SuspiciousCharKind::UnusualLineTerminator);
    assert_eq!(found[3].kind, SuspiciousCharKind::ControlChar);
    assert_eq!(found[4].kind, SuspiciousCharKind::ZeroWidthInvisible);
}

#[test]
fn three_way_merge_auto_merges_and_resolves_conflicts() {
    // Disjoint edits auto-merge.
    let base = "a\nb\nc\nd\n";
    let ours = "A\nb\nc\nd\n";
    let theirs = "a\nb\nc\nD\n";
    let clean = compute_three_way_merge(base, ours, theirs);
    assert_eq!(clean.conflict_count(), 0);
    assert_eq!(clean.materialize("ours", "theirs"), "A\nb\nc\nD\n");

    // Identical concurrent edit auto-merges.
    let same = compute_three_way_merge("a\nb\n", "a\nB\n", "a\nB\n");
    assert_eq!(same.conflict_count(), 0);
    assert_eq!(same.materialize("ours", "theirs"), "a\nB\n");

    // Divergent overlapping edit emits diff3 markers until resolved.
    let mut conflict = compute_three_way_merge("a\nb\nc\n", "a\nOURS\nc\n", "a\nTHEIRS\nc\n");
    assert_eq!(conflict.conflict_count(), 1);
    assert_eq!(conflict.unresolved_count(), 1);
    let markers = conflict.materialize("HEAD", "branch");
    assert!(
        markers.contains("<<<<<<< HEAD\nOURS\n||||||| base\nb\n=======\nTHEIRS\n>>>>>>> branch\n")
    );

    assert!(conflict.resolve_conflict(1, MergeResolution::BothOursFirst));
    assert_eq!(conflict.unresolved_count(), 0);
    assert_eq!(
        conflict.materialize("HEAD", "branch"),
        "a\nOURS\nTHEIRS\nc\n"
    );
}
