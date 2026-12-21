# t-crate-srx-editor

Author: Sarvex ☠ Jatasra
Version: 0.1.0-alpha.2
Status: Done
Standard: ASD-STE100 Issue 9

## Changes

* Switch workspace `ropey` to LF-only mode (`default-features = false, features = ["simd"]`) to match `tree-sitter` rows.
* Add `byte_to_line`, `byte_to_line_byte_col`, and `line_byte_range` to `TextBuffer` with `O(log N)` `RopeBuffer` overrides.
* Fix CRLF and LF serialization across chunk boundaries, prevent double BOMs, and normalize multi-cursor state (`FF-041`, `FF-124`).
* Add bounded inline word diff on UAX #29 boundaries, deduplicate moved blocks, and re-anchor annotations with outward BLAKE3 hashes.
* Update `TokenStore` to reject stale revisions and keep blocked spans intact. Add `tokens_in_range`, atomic `apply_batch`, and `TokenizeCursor` (`FF-042`).
* Gate `std::time::Instant` off `wasm32` and add `extract_syntax_tokens`. Update `native_ts::to_input_edit` to call `byte_to_line_byte_col` (`O(log N)` on `RopeBuffer`).
* Add pre-compiled `GlobPattern`, `GlobFilterSet`, `GitIgnoreRules`, binary detection, bounded previews, and `search_workspace_source` (`FF-043`).
* Mark epic `e-cp0c-selfhost` (`8/8`) as `done` and set epic `e-cp0d-desktop` to `todo`.
