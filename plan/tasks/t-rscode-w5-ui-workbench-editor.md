<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7c73-7bd6-9083-ea686f12a421"
key = "t-rscode-w5-ui-workbench-editor"
kind = "task"
title = "Wire full RSCode workbench, EditorGrid, LSP overlays, Find/Replace, 3-way merge, and SCM graph into srx-ui"
status = "todo"
priority = "p0"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-rscode-w2-lsp-client", "t-rscode-w3-workbench-kit"]

[ext]
checkpoint = "0G"
crates = ["srx-ui", "srx-drive"]
freeze = ["FF-146", "FF-147", "FF-148", "FF-149", "FF-151"]
milestone = "v0.1.0"
spec = "specs/surfaces.md"
```

# Wire full RSCode workbench, EditorGrid, LSP overlays, Find/Replace, 3-way merge, and SCM graph into srx-ui

## Scope

Wire the complete pure-Rust IDE workbench into `crates/srx-ui` and verify visual/perf gates with `srx-drive` (`FF-146`–`FF-149`, `FF-151`).
Connect `EditorGrid` split groups, tabs, Secondary Side Bar, Bottom Panel, Breadcrumbs, Command Palette, Find/Replace, folding, brackets, wrap, minimap, sticky scroll, snippets, LSP overlays, 3-way merge editor, multi-diff toggle, Quick Diff gutter, SCM Graph, and Timeline.

## Acceptance Criteria

* Keep zero uninvolved `PartViewHost` redraws and meet `VER-SURF-55` latency targets.
* Keep zero `libwebkit*`, `libgtk*`, or `WebView2` linkage inside `srx-ui`.

## Verification

* `cargo test -p srx-ui -p srx-drive`
* `cargo clippy -p srx-ui -p srx-drive --all-targets -- -D warnings`
