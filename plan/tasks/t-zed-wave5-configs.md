<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0006-7000-8000-000000000006"
key = "t-zed-wave5-configs"
kind = "task"
title = "Implement Zed JSONC configs, styles, settings UI, and CLI DX"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave4-collab-polish"]
labels = ["checkpoint-0h", "zed-parity", "wave-5"]

[ext]
checkpoint = "0H"
crates = ["srx-kit", "srx-ui", "srx"]
freeze = ["FF-204", "FF-205"]
milestone = "v0.1.0"
spec = "features/freeze.md"
```

# Implement Zed JSONC configs, styles, settings UI, and CLI DX

## Scope

Add passive JSONC importers for Zed `settings.json`, `keymap.json`, `debug.json`, `snippets/*.json`, and `themes/*.json`.
Add relative line numbers, Git gutter marks, modeline loading, Quick-Open prefixes, Settings UI controls, and `srx zed import`.

## Acceptance Criteria

* Strip unsafe settings keys, forbidden debug env vars, and vendor cloud URLs during passive import.
* Apply tighten-only merge rules between user and workspace settings.
* Gate `.zed/tasks.json` and `.zed/debug.json` execution behind explicit workspace trust.
* Support `:line`, `@symbol`, and `>` command prefixes in the Command Palette.
* Expose Zed toggles in the Settings modal, status bar, inspector card, and `srx zed import`.
* Block all mutating Zed actions on read-only TV kiosks.

## Summary of Changes

* Added `srx-kit::zed_config` with passive JSONC importers, base keymap presets, and tighten-only settings merge.
* Added `GutterMarkKind`, passive `modeline` parsing, and bounded diff gutter marks in `srx-ui::workspace`.
* Wired Classic/Delta layout toggle, relative line numbers, Inline Assistant bar, edit prediction ghost text, snippet insert, Settings modal rows, status bar pills, and inspector controls into `srx-ui`.
* Added `srx zed import` CLI DX command in `crates/srx/src/zed_dx.rs`.
