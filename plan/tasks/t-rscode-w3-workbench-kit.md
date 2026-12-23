<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2a21b-7b04-7695-b274-217b6246e0a3"
key = "t-rscode-w3-workbench-kit"
kind = "task"
title = "Implement srx-kit EditorGrid, QuickInput palette, panels, breadcrumbs, settings/keybindings, and VS Code importer"
status = "done"
priority = "p0"
epic = "e-cp0g-rscode-parity"
depends_on = ["t-rscode-w1-editor-core", "t-crate-srx-ui"]

[ext]
checkpoint = "0G"
crates = ["srx-kit"]
freeze = ["FF-075", "FF-148", "FF-149", "FF-150"]
milestone = "v0.1.0"
spec = "specs/surfaces.md"
```

# Implement srx-kit EditorGrid, QuickInput palette, panels, breadcrumbs, settings/keybindings, and VS Code importer

## Scope

Implement headless workbench models inside `crates/srx-kit` (`FF-075`, `FF-148`, `FF-149`, `FF-150`):
* `EditorGrid` split groups, pinned/preview/MRU tabs, Secondary Side Bar, Bottom Panel, Breadcrumbs, Zen Mode, Centered/Named Layouts, Custom Menu Bar, and Context Menus.
* Unified `QuickInput` Command Palette and Quick Open (`>`, `@`, `#`, `:`, `term`, `view`, `debug`, `ext` prefixes).
* GUI Settings and Keybindings models plus passive one-way VS Code settings/keybindings/theme importer.

## Acceptance Criteria

* Keep `srx-kit` headless (`#![forbid(unsafe_code)]`, `wasm32`-clean, zero `gpui`).
* Enforce tighten-only `ConfigLayer` precedence on imported VS Code configs.

## Verification

* `cargo test -p srx-kit`
* `cargo clippy -p srx-kit --all-targets -- -D warnings`
