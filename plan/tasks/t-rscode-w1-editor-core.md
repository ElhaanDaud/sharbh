<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-797a-7d03-ad9c-a0ac47537f32"
key = "t-rscode-w1-editor-core"
kind = "task"
title = "Implement srx-editor undo history, find/replace, folding, brackets, wrap, snippets, and 3-way merge"
status = "todo"
priority = "p0"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-crate-srx-editor"]

[ext]
checkpoint = "0G"
crates = ["srx-editor"]
freeze = ["FF-046", "FF-145", "FF-146"]
milestone = "v0.1.0"
spec = "features/editor.md"
```

# Implement srx-editor undo history, find/replace, folding, brackets, wrap, snippets, and 3-way merge

## Scope

Implement Wave 1 pure-Rust editor core modules inside `crates/srx-editor` with zero new external dependencies:
* `history.rs` (`FF-145`): bounded `UndoRedoStack`, `AutoSavePolicy`, `ReadOnlyGuard`, `SaveConflictStatus`, and `LocalHistoryRing`.
* `editing.rs` (`FF-146`): in-buffer Find/Replace with preserve-case, `FoldState` synced to `FenwickHeightIndex`, bracket matching and colorization, grapheme-safe word wrap, sticky scroll, minimap slice, snippet expansion and tabstops, and suspicious Unicode/control-char scanner.
* `diff.rs` (`FF-046`, `FF-151`): `ThreeWayMergeDoc` with auto-merge, conflict resolution modes, and diff3 marker materialization.

## Acceptance Criteria

* Keep `#![forbid(unsafe_code)]`, `#![deny(rust_2018_idioms)]`, zero `unwrap`/`expect`, and `wasm32` safety.
* Add zero external crates to `crates/srx-editor/Cargo.toml`.

## Verification

* `cargo test -p srx-editor` and `cargo test -p srx-editor --no-default-features`
* `cargo test -p srx-kit -p srx-ui -p srx-drive`
* `cargo clippy -p srx-editor -p srx-kit -p srx-ui --all-targets -- -D warnings`
* `cargo tree -p srx-editor --depth 1`
