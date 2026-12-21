<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ac70-761d-92ec-d80dd7b29673"
key = "t-crate-srx-editor"
kind = "task"
title = "Implement srx-editor rope buffer, diff, TokenStore, and search"
status = "done"
priority = "p1"
epic = "e-cp0d-desktop"
depends_on = ["t-crate-srx-vcs"]
labels = ["checkpoint-0d", "editor"]

[ext]
checkpoint = "0D"
crates = ["srx-editor"]
freeze = ["FF-041", "FF-042", "FF-043", "FF-124"]
milestone = "v0.1.0-alpha.1"
spec = "features/editor.md"
```

# Implement srx-editor rope buffer, diff, TokenStore, and search

## Scope

Implement `FF-041`, `FF-042`, `FF-043`, and `FF-124` inside `crates/srx-editor`.
Add no new external Cargo dependencies.
Keep `#![forbid(unsafe_code)]`, `#![deny(rust_2018_idioms)]`, and `wasm32` safety without `Instant::now()`.
Defer undo and redo history out of `RopeBuffer`.

## Summary of Changes

* Switch workspace `ropey` to LF-only mode (`default-features = false, features = ["simd"]`).
* Add `byte_to_line`, `byte_to_line_byte_col`, and `line_byte_range` to `TextBuffer` with `O(log N)` `RopeBuffer` overrides.
* Fix CRLF and LF serialization across chunk boundaries, prevent double BOMs, and detect the first newline (`FF-124`).
* Add `CursorSelection` helpers, `MultiCursorState::normalize` (`1_024` limit), `apply_multi_cursor_replace`, and `step_multi_cursor_grapheme`.
* Add shared bounded `lcs_diff_ops`, `WordDiffSegment`, `compute_word_diff`, and `compute_word_diff_bounded` (`FF-041`).
* Remove duplicate moved blocks in `detect_moved_blocks`. Compute BLAKE3 hashes outward from the anchor in `reanchor_annotation`.
* Replace `TokenStore::apply_tokens` with a sorted merge with no overlaps. Reject stale revisions and keep blocked spans intact (`FF-042`).
* Add `tokens_in_range`, atomic `apply_batch`, `scope_id_for_name`, `TokenizeCursor`, `tokenize_slice`, `extract_syntax_tokens`, and `native_ts::extract_tree_tokens` (non-`wasm32` `native-ts`).
* Gate `std::time::Instant` off `wasm32` inside `crates/srx-editor/src/tokens.rs`.
* Add pre-compiled `GlobPattern`, `GlobFilterSet`, `GitIgnoreRules`, `is_likely_binary`, bounded previews, and host-agnostic `search_workspace_source` (`FF-043`).

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Pass Cargo license allowlist checks and crate isolation checks.
* Keep `srx-kit`, `srx-ui`, and `srx-drive` compatible without changes.

## Verification

* `cargo test -p srx-editor` and `cargo test -p srx-editor --no-default-features`
* `cargo test -p srx-kit -p srx-ui -p srx-drive`
* `cargo clippy --workspace --all-targets -- -D warnings`
* `cargo tree -p srx-editor --depth 1`
