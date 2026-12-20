//! Verification suite for `srx-editor` (`VER-SURF-01..04`, `20`, `36`, `38`, `INV-SURF-03`, `15`).

use proptest::prelude::*;
use srx_editor::{
    AnnotationAnchorStatus, BoundedFallbackHighlighter, BufferError, CursorSelection,
    DefaultModalEngine, DiffOp, FenwickHeightIndex, GhostPredictionState, GlobPattern, GotoQuery,
    HashAnchoredAnnotation, HeightIndex, HelixSubMode, ImePreedit, KeymapMode, LineEnding,
    MirrorText, ModalEngine, PartialAcceptKind, RopeBuffer, SearchQuery, SyntaxFallback,
    TabArbitrationPolicy, TabDecision, TextBuffer, TextEdit, TokenQuality, TokenSpan, TokenStore,
    VimSubMode, accept_prediction_partial, arbitrate_tab, compute_buffer_diff,
    compute_line_blake3_prefix, compute_line_diff, reanchor_annotation, score_fuzzy, search_buffer,
};
use srx_proto::{
    BufferRev, ByteOffset, ByteSpan, CharOffset, Oid, RepoHashAlgo, TrustRank, Utf16UnitOffset,
};
use std::time::Duration;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn ver_surf_01_offset_round_trip_unicode_and_crlf(
        s in "([a-zA-Z0-9é中🚀\r\n]|👨‍👩‍👧‍👦){0,64}"
    ) {
        let buf = RopeBuffer::from_str(&s);
        let total_chars = buf.len_chars().0;
        let mut expected_bytes = 0u64;
        let mut expected_u16 = 0u64;

        for (i, ch) in s.chars().enumerate() {
            let c_off = CharOffset(i as u64);
            let b_off = ByteOffset(expected_bytes);
            let u_off = Utf16UnitOffset(expected_u16);

            prop_assert_eq!(buf.char_to_byte(c_off), Ok(b_off));
            prop_assert_eq!(buf.byte_to_char(b_off), Ok(c_off));
            prop_assert_eq!(buf.char_to_utf16(c_off), Ok(u_off));
            prop_assert_eq!(buf.utf16_to_char(u_off), Ok(c_off));

            expected_bytes += ch.len_utf8() as u64;
            expected_u16 += ch.len_utf16() as u64;
        }
        prop_assert_eq!(buf.len_chars(), CharOffset(total_chars));
        prop_assert_eq!(buf.len_bytes(), ByteOffset(expected_bytes));
        prop_assert_eq!(buf.len_utf16(), Utf16UnitOffset(expected_u16));
    }
}

#[test]
fn ver_surf_02_atomic_batch_rejects_stale_overlap_boundary_and_readonly() {
    let mut buf = RopeBuffer::from_str("hello 🚀 world");
    let orig = buf.slice_utf8(ByteOffset(0)..buf.len_bytes()).ok();
    assert_eq!(orig.as_deref(), Some("hello 🚀 world"));

    // Stale revision fails cleanly.
    assert_eq!(
        buf.apply_batch(
            BufferRev(99),
            &[TextEdit {
                range: ByteOffset(0)..ByteOffset(5),
                replacement: "hi".into(),
            }]
        ),
        Err(BufferError::RevisionMismatch {
            expected: BufferRev(99),
            actual: BufferRev(0),
        })
    );

    // Mid-UTF-8 emoji boundary fails cleanly.
    assert_eq!(
        buf.apply_batch(
            BufferRev(0),
            &[TextEdit {
                range: ByteOffset(7)..ByteOffset(8),
                replacement: "x".into(),
            }]
        ),
        Err(BufferError::InvalidBoundary(ByteOffset(7)))
    );

    // Overlapping edits fail atomically without mutating buffer.
    assert_eq!(
        buf.apply_batch(
            BufferRev(0),
            &[
                TextEdit {
                    range: ByteOffset(0)..ByteOffset(5),
                    replacement: "a".into(),
                },
                TextEdit {
                    range: ByteOffset(3)..ByteOffset(6),
                    replacement: "b".into(),
                },
            ]
        ),
        Err(BufferError::OverlappingEdits)
    );

    // Duplicate zero-width insert point fails cleanly.
    assert_eq!(
        buf.apply_batch(
            BufferRev(0),
            &[
                TextEdit {
                    range: ByteOffset(0)..ByteOffset(0),
                    replacement: "a".into(),
                },
                TextEdit {
                    range: ByteOffset(0)..ByteOffset(0),
                    replacement: "b".into(),
                },
            ]
        ),
        Err(BufferError::OverlappingEdits)
    );

    // Out-of-bounds fails cleanly.
    assert!(matches!(
        buf.validate_span(ByteSpan {
            start: ByteOffset(0),
            end: ByteOffset(999),
            rev: BufferRev(0),
        }),
        Err(BufferError::OutOfBounds { .. })
    ));

    // Buffer remained completely untouched across all rejected operations.
    assert_eq!(buf.rev(), BufferRev(0));
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hello 🚀 world")
    );

    // Disjoint multi-cursor batch applies atomically in descending order.
    let next_rev = buf.apply_batch(
        BufferRev(0),
        &[
            TextEdit {
                range: ByteOffset(0)..ByteOffset(5),
                replacement: "hi".into(),
            },
            TextEdit {
                range: ByteOffset(11)..ByteOffset(16),
                replacement: "srx".into(),
            },
        ],
    );
    assert_eq!(next_rev, Ok(BufferRev(1)));
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("hi 🚀 srx")
    );

    // Read-only rejects edits and checkpoint restore.
    let cp = buf
        .checkpoint()
        .unwrap_or_else(|e| panic!("checkpoint: {e}"));
    buf.set_read_only(true);
    assert_eq!(
        buf.apply_batch(
            BufferRev(1),
            &[TextEdit {
                range: ByteOffset(0)..ByteOffset(2),
                replacement: "no".into(),
            }]
        ),
        Err(BufferError::ReadOnlyBuffer)
    );
    assert_eq!(
        buf.restore_checkpoint(&cp),
        Err(BufferError::ReadOnlyBuffer)
    );
}

#[test]
fn ver_surf_03_inv_surf_15_large_rope_and_bounded_fallback() {
    let chunk = "pub fn demo_line() -> u64 { 42 }\n";
    let repeats = 700_000usize; // ~23.1 MB (> 20 MB RSCode cutoff)
    let mut big = String::with_capacity(chunk.len() * repeats);
    for _ in 0..repeats {
        big.push_str(chunk);
    }
    let mut buf = RopeBuffer::from_str(&big);
    assert!(buf.len_bytes().0 > 20 * 1024 * 1024);
    assert_eq!(
        buf.apply_batch(
            BufferRev(0),
            &[TextEdit {
                range: ByteOffset(0)..ByteOffset(3),
                replacement: "fn ".into(),
            }]
        ),
        Ok(BufferRev(1))
    );
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..ByteOffset(12))
            .ok()
            .as_deref(),
        Some("fn  fn demo_")
    );

    let hi = BoundedFallbackHighlighter::default();
    let minified = "let x=1;".repeat(1_250); // 10,000 bytes > 4,096 cap
    assert!(hi.highlight_line(0, &minified, 4_096).is_empty());
    assert!(!hi.highlight_line(0, "pub fn ok() {}", 4_096).is_empty());
}

#[test]
fn ver_surf_04_20_36_38_modal_goto_tab_ime_and_zeta2() {
    assert_eq!(
        GotoQuery::parse("@TokenStore"),
        GotoQuery::Symbol("TokenStore".into())
    );
    assert_eq!(GotoQuery::parse(":42"), GotoQuery::Line(42));
    assert_eq!(
        GotoQuery::parse(">morph"),
        GotoQuery::Command("morph".into())
    );
    assert_eq!(
        GotoQuery::parse("src/lib.rs"),
        GotoQuery::File("src/lib.rs".into())
    );

    let mut modal = DefaultModalEngine::new();
    assert!(!modal.ime_suspended());
    assert_eq!(modal.leader_key(), "Ctrl+K");
    assert!(!modal.leader_hud("").is_empty());
    let labels = modal.jump_labels(20);
    assert_eq!(labels.len(), 20);
    assert!(labels.iter().all(|l| l.len() == 2));

    modal.set_mode(KeymapMode::Vim);
    assert_eq!(modal.leader_key(), "Space");
    assert!(modal.ime_suspended());
    modal.set_vim_sub_mode(VimSubMode::Insert);
    assert!(!modal.ime_suspended());

    modal.set_mode(KeymapMode::Helix);
    assert!(modal.ime_suspended());
    modal.set_helix_sub_mode(HelixSubMode::Insert);
    assert!(!modal.ime_suspended());

    // VER-SURF-20: Tab arbitration produces exactly one target.
    assert_eq!(
        arbitrate_tab(TabArbitrationPolicy::LspMenuFirst, true, true, false),
        TabDecision::AcceptLsp
    );
    assert_eq!(
        arbitrate_tab(TabArbitrationPolicy::PredictionFirst, true, true, false),
        TabDecision::AcceptPrediction
    );
    assert_eq!(
        arbitrate_tab(TabArbitrationPolicy::DedicatedKey, true, true, false),
        TabDecision::AcceptLsp
    );
    assert_eq!(
        arbitrate_tab(TabArbitrationPolicy::DedicatedKey, true, true, true),
        TabDecision::AcceptPrediction
    );

    // VER-SURF-36: CJK IME preedit never mutates BufferRev; ZWJ grapheme stepping.
    let mut buf = RopeBuffer::from_str("a👨‍👩‍👧‍👦b");
    buf.set_preedit(Some(ImePreedit {
        anchor: CharOffset(1),
        text: "漢".into(),
        cursor_range: Some((0, 1)),
    }));
    assert_eq!(buf.rev(), BufferRev(0));
    let sel = CursorSelection {
        anchor: CharOffset(1),
        head: CharOffset(1),
        preferred_col: Some(7),
    };
    let stepped = buf
        .step_cursor_grapheme(sel, true, false)
        .unwrap_or_else(|e| panic!("step fwd: {e}"));
    assert_eq!(stepped.head, CharOffset(buf.len_chars().0 - 1));
    assert_eq!(stepped.preferred_col, Some(7));
    let back = buf
        .step_cursor_grapheme(stepped, false, false)
        .unwrap_or_else(|e| panic!("step back: {e}"));
    assert_eq!(back.head, CharOffset(1));

    // VER-SURF-38: Zeta2 partial accept and stale revision cancellation.
    let pred = GhostPredictionState {
        target_line: 3,
        suggestion: "hello world\nsecond line".into(),
        buffer_rev: BufferRev(0),
    };
    assert!(accept_prediction_partial(&pred, BufferRev(1), PartialAcceptKind::Word).is_none());
    let (word, rest) = accept_prediction_partial(&pred, BufferRev(0), PartialAcceptKind::Word)
        .unwrap_or_else(|| panic!("word accept failed"));
    assert_eq!(word, "hello");
    let rest = rest.unwrap_or_else(|| panic!("expected remainder"));
    let (line, rest2) = accept_prediction_partial(&rest, BufferRev(0), PartialAcceptKind::Line)
        .unwrap_or_else(|| panic!("line accept failed"));
    assert_eq!(line, " world\n");
    let rest2 = rest2.unwrap_or_else(|| panic!("expected second line"));
    assert_eq!(rest2.target_line, 4);
    let (hunk, done) = accept_prediction_partial(&rest2, BufferRev(0), PartialAcceptKind::Hunk)
        .unwrap_or_else(|| panic!("hunk accept failed"));
    assert_eq!(hunk, "second line");
    assert!(done.is_none());
}

#[test]
fn fenwick_height_diff_reanchor_tokens_search_and_bom_hostsync() {
    // Fenwick height index.
    let mut hi = FenwickHeightIndex::new(10, 20);
    assert_eq!(hi.total_height_px(), 200);
    hi.set_block_height(2, 60);
    assert_eq!(hi.total_height_px(), 240);
    assert_eq!(hi.line_to_y(3), 100);
    assert_eq!(hi.y_to_line(50), 2);
    assert_eq!(hi.y_to_line(105), 3);

    // Line diff + moved block detection.
    let old = "a\nb\nc\nd\ne\n";
    let new = "a\nd\ne\nb\nc\n";
    let report = compute_line_diff(old, new);
    assert!(!report.hunks.is_empty());
    assert!(report.hunks[0].lines.iter().any(|l| l.op != DiffOp::Equal));
    assert!(!report.moved_blocks.is_empty());

    let b1 = RopeBuffer::from_str("line1\nline2\n");
    let b2 = RopeBuffer::from_str("line1\nline2_mod\n");
    let bd = compute_buffer_diff(&b1, &b2).unwrap_or_else(|e| panic!("buf diff: {e}"));
    assert_eq!(bd.added_lines, 1);
    assert_eq!(bd.deleted_lines, 1);

    // HashAnchoredAnnotation exact, relocated, and orphaned.
    let ann = HashAnchoredAnnotation {
        annotation_id: [1u8; 16],
        file_path: "src/main.rs".into(),
        base_oid: Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32])
            .unwrap_or_else(|| panic!("valid sha256 oid")),
        line_start: 2,
        line_end: 3,
        line_blake3_prefix: compute_line_blake3_prefix("let a = 1;\nlet b = 2;"),
        trust_rank: TrustRank::OperatorSigned,
        body: "check overflow".into(),
    };
    assert_eq!(
        reanchor_annotation(&ann, "fn main() {\nlet a = 1;\nlet b = 2;\n}"),
        AnnotationAnchorStatus::Exact
    );
    assert_eq!(
        reanchor_annotation(&ann, "// header\n\nfn main() {\nlet a = 1;\nlet b = 2;\n}"),
        AnnotationAnchorStatus::Relocated {
            new_start: 4,
            new_end: 5
        }
    );
    assert_eq!(
        reanchor_annotation(&ann, "totally different"),
        AnnotationAnchorStatus::Orphaned
    );

    // TokenStore min_quality and incremental byte shifting.
    let mut store = TokenStore::new();
    store.apply_tokens(
        BufferRev(0),
        TokenQuality::TreeSitter,
        &[TokenSpan {
            range: ByteOffset(10)..ByteOffset(15),
            scope_id: 2,
            quality: TokenQuality::TreeSitter,
        }],
    );
    // Lower heuristic token cannot override TreeSitter token.
    store.apply_tokens(
        BufferRev(0),
        TokenQuality::Heuristic,
        &[TokenSpan {
            range: ByteOffset(10)..ByteOffset(15),
            scope_id: 99,
            quality: TokenQuality::Heuristic,
        }],
    );
    assert_eq!(store.tokens().len(), 1);
    assert_eq!(store.tokens()[0].scope_id, 2);
    store.apply_edit(
        BufferRev(1),
        &TextEdit {
            range: ByteOffset(0)..ByteOffset(2),
            replacement: "abcd".into(),
        },
    );
    assert_eq!(store.tokens()[0].range, ByteOffset(12)..ByteOffset(17));

    let mirror = MirrorText::from_buffer(&b1).unwrap_or_else(|e| panic!("mirror: {e}"));
    let processed = store.tokenize_with_budget(
        &mirror,
        &BoundedFallbackHighlighter::default(),
        0,
        4_096,
        Duration::from_millis(1),
    );
    assert!(processed >= 1);

    // Glob, fuzzy score, and two-pass literal search.
    assert!(GlobPattern::new("crates/**/src/*.rs").matches("crates/srx-editor/src/lib.rs"));
    assert!(!GlobPattern::new("!*.lock").matches("Cargo.lock"));
    let m1 = score_fuzzy("se", "src/srx_editor.rs").unwrap_or_else(|| panic!("fuzzy"));
    let m2 = score_fuzzy("se", "x/y/z/something_else.rs").unwrap_or_else(|| panic!("fuzzy"));
    assert!(m1.score > m2.score);
    let hits = search_buffer(&b1, &SearchQuery::literal("LINE2"))
        .unwrap_or_else(|e| panic!("search: {e}"));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].line, 2);

    // UTF-8 BOM + CRLF preservation and HostSync edit-before-query flush.
    let raw = b"\xEF\xBB\xBFhello\r\nworld\r\n";
    let mut enc_buf = RopeBuffer::from_bytes(raw).unwrap_or_else(|e| panic!("utf8: {e}"));
    assert!(enc_buf.encoding().utf8_bom);
    assert_eq!(enc_buf.encoding().line_ending, LineEnding::Crlf);
    assert_eq!(enc_buf.to_bytes(), raw);
    assert!(!enc_buf.flush_host_sync());
    assert!(
        enc_buf
            .apply_batch(
                BufferRev(0),
                &[TextEdit {
                    range: ByteOffset(0)..ByteOffset(0),
                    replacement: "x".into(),
                }]
            )
            .is_ok()
    );
    assert!(enc_buf.host_sync().dirty_since_query);
    assert!(enc_buf.flush_host_sync());
    assert!(!enc_buf.host_sync().dirty_since_query);
}

#[test]
fn editor_hardening_glob_redos_checkpoint_digest_unicode_search_and_diff_bounds() {
    // Adversarial glob pattern completes quickly without exponential backtracking.
    let deep = "a/".repeat(40) + "end";
    let start = std::time::Instant::now();
    assert!(!GlobPattern::new("**/**/**/**/**/**/z").matches(&deep));
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "glob match took too long: {:?}",
        start.elapsed()
    );
    assert!(GlobPattern::new("crates/**/src/*.rs").matches("crates/src/lib.rs"));
    assert!(GlobPattern::new("crates/**/src/*.rs").matches("crates/a/b/src/lib.rs"));
    assert!(!GlobPattern::new("[!a]").matches("/"));

    // Tampered checkpoint digest is rejected without mutating buffer.
    let mut buf = RopeBuffer::from_str("original");
    let mut cp = buf
        .checkpoint()
        .unwrap_or_else(|e| panic!("checkpoint: {e}"));
    cp.snapshot = "tampered".to_owned();
    assert_eq!(
        buf.restore_checkpoint(&cp),
        Err(BufferError::CorruptCheckpoint)
    );
    assert_eq!(
        buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
            .ok()
            .as_deref(),
        Some("original")
    );

    // Non-ASCII case-insensitive search emits valid UTF-8 byte ranges accepted by slice_utf8.
    let ubuf = RopeBuffer::from_str("prefix İ suffix K end");
    for needle in ["i", "İ", "k", "K"] {
        let hits = search_buffer(&ubuf, &SearchQuery::literal(needle))
            .unwrap_or_else(|e| panic!("search {needle}: {e}"));
        for hit in hits {
            assert!(
                ubuf.slice_utf8(hit.range).is_ok(),
                "invalid UTF-8 slice for needle {needle}"
            );
        }
    }

    // reanchor_annotation handles line_end = u32::MAX without overflow.
    let ann = HashAnchoredAnnotation {
        annotation_id: [3u8; 16],
        file_path: "src/lib.rs".into(),
        base_oid: Oid::from_slice(RepoHashAlgo::Sha256, &[4u8; 32])
            .unwrap_or_else(|| panic!("valid sha256 oid")),
        line_start: 1,
        line_end: u32::MAX,
        line_blake3_prefix: [0u8; 8],
        trust_rank: TrustRank::OperatorSigned,
        body: "overflow check".into(),
    };
    assert_eq!(
        reanchor_annotation(&ann, "line1\nline2"),
        AnnotationAnchorStatus::Orphaned
    );

    // Repeated lines complete quickly in compute_line_diff.
    let old_rep = "\n".repeat(500) + "a\n";
    let new_rep = "b\n".to_owned() + &"\n".repeat(500);
    let diff_start = std::time::Instant::now();
    let _rep = compute_line_diff(&old_rep, &new_rep);
    assert!(
        diff_start.elapsed() < Duration::from_secs(1),
        "compute_line_diff took too long: {:?}",
        diff_start.elapsed()
    );

    // TokenStore::apply_edit ignores inverted ranges without corrupting rev or spans.
    let mut store = TokenStore::new();
    store.apply_tokens(
        BufferRev(1),
        TokenQuality::TreeSitter,
        &[TokenSpan {
            range: ByteOffset(4)..ByteOffset(8),
            scope_id: 5,
            quality: TokenQuality::TreeSitter,
        }],
    );
    store.apply_edit(
        BufferRev(2),
        &TextEdit {
            range: ByteOffset(6)..ByteOffset(2),
            replacement: "bad".into(),
        },
    );
    assert_eq!(store.rev(), BufferRev(1));
    assert_eq!(store.tokens().len(), 1);
    assert_eq!(store.tokens()[0].range, ByteOffset(4)..ByteOffset(8));

    // TokenStore::tokenize_with_budget ignores out-of-bounds spans from fallback highlighters.
    struct BadHighlighter;
    impl SyntaxFallback for BadHighlighter {
        fn supports_extension(&self, _ext: &str) -> bool {
            true
        }
        fn highlight_line(
            &self,
            _line_idx: u64,
            _text: &str,
            _max_line_bytes: usize,
        ) -> Vec<(std::ops::Range<ByteOffset>, String)> {
            vec![(ByteOffset(0)..ByteOffset(999), "bogus".into())]
        }
    }
    let mirror = MirrorText {
        rev: BufferRev(5),
        text: "abc".into(),
    };
    let processed = store.tokenize_with_budget(
        &mirror,
        &BadHighlighter,
        0,
        4_096,
        Duration::from_millis(10),
    );
    assert_eq!(processed, 1);
    assert_eq!(store.rev(), BufferRev(5));
    assert_eq!(store.tokens().len(), 1);

    // Leader HUD matches sub-chords strictly on token boundaries.
    let modal = DefaultModalEngine::new();
    assert_eq!(modal.leader_hud("w").len(), 1);
    assert_eq!(
        modal.leader_hud("w").first().map(|e| e.chord.as_str()),
        Some("w m")
    );
    assert!(modal.leader_hud("wo").is_empty());
}
