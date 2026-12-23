<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0002-7000-8000-000000000002"
key = "t-zed-wave1-editor-lsp"
kind = "task"
title = "Implement GPUI editor canvas, multibuffer, splits, palette, LSP, and Vim/Helix engine"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-crate-srx-ui", "t-crate-srx-editor", "t-crate-srx-verify-index"]
labels = ["checkpoint-0h", "zed-parity", "wave-1"]

[ext]
checkpoint = "0H"
crates = ["srx-editor", "srx-index", "srx-kit", "srx-ui"]
freeze = ["FF-155", "FF-156", "FF-157", "FF-158", "FF-159"]
milestone = "v0.1.0"
spec = "features/editor.md"
```

# Implement GPUI editor canvas, multibuffer, splits, palette, LSP, and Vim/Helix engine

## Scope

Implement clean-room `MIT` Wave 1 Zed Editor parity in `srx-editor`, `srx-index`, `srx-kit`, and `srx-ui`.
Keep RSCode Checkpoint `0G` (`srx-editor::{editing,history}`, 3-way merge) and Antigravity UI controls intact.

## Acceptance Criteria

* Add `UndoTree`, `FoldIndex`, passive modelines, `MultiBuffer`, and full Vim/Helix modal execution in `srx-editor`.
* Add `16`-language registry, passive toolchain detection, and bounded JSON-RPC `2.0` LSP client in `srx-index`.
* Add `SplitNode` pane tree, tab bar, MRU switcher, docks, and fuzzy `CommandPalette` in `srx-kit`.
* Upgrade `srx-ui` to render interactive split-pane editor tabs, syntax spans, gutter markers, breadcrumbs, and Command Palette overlay.

## Summary of Changes

* Added `UndoTree`, `FoldIndex`, passive modelines, `MultiBuffer`, and Vim/Helix modal execution in `srx-editor` alongside RSCode Checkpoint `0G` (`editing`, `history`, 3-way merge).
* Added the `16`-language registry and passive toolchain detection (`srx-index::language`) alongside the bounded JSON-RPC `2.0` LSP client (`srx-index::lsp_client`).
* Added `SplitNode` pane tree, tab bar, MRU switcher, docks, and fuzzy `CommandPalette` in `srx-kit`.
* Wired Zed editor controls (`EditorCanvas`, keymap mode cycling, undo/redo, code folding chevrons, breadcrumbs, split panes, and palette actions) into `srx-ui` and the modular `gpui` desktop workbench.
