<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4d2c-770d-ac11-30c067510b17"
key = "t-v02-editor-plan-ui"
kind = "task"
title = "Add interactive Plan DAG canvas, SCM swimlane, notebooks, and Test Explorer"
status = "todo"
priority = "p2"
epic = "e-v02-platform"
depends_on = ["t-v02-index-vault-graph"]
labels = ["v0.2.0", "editor", "ui", "tui"]

[ext]
checkpoint = "2A"
crates = ["srx-editor", "srx-vcs", "srx-kit", "srx-ui", "srx-tui", "srx-icons"]
freeze = ["FF-009", "FF-045", "FF-046", "FF-049", "FF-050", "FF-051", "FF-052", "FF-054", "FF-055", "FF-064", "FF-066", "FF-075", "FF-129"]
milestone = "v0.2.0"
spec = "specs/surfaces.md"
```

# Add interactive Plan DAG canvas, SCM swimlane, notebooks, and Test Explorer

## Scope

Deliver `v0.2.0` workbench UI, editor, theme, and optional terminal features.

* Add interactive Desktop/TUI Kanban plus off-thread Sugiyama/Manhattan DAG canvas (`FF-129`).
* Add SCM swimlane history and `3`-way merge view (`FF-046`), pure-Rust `json_edit` (`FF-045`), and CSV/TSV preview (`FF-049`).
* Expand formatter presets (`26`, `FF-050`), WYSIWYG/LaTeX Markdown (`FF-051`), and `srx-media://` streams (`FF-052`).
* Add trust-gated notebooks (`FF-054`), Test Explorer (`FF-055`), `33+` WCAG themes (`FF-064`), safe repo icons (`FF-009`), passive terminal config importers (`FF-075`), and opt-in `ghostty-vt` CI (`FF-066`).

## Acceptance Criteria

* Keep `< 4 ms` frustum-culled `PartView` updates and zero untrusted script execution.
* Require explicit trust grants before notebook kernel spawn and scope `srx-media://` byte ranges by capability token.
* Reject SVG DTDs, entity bombs, external fetches, and oversized rasters in repo icon detection.

## Extensive Verification Plan

* Add unit tests for `json_edit`, DAG layout bounds, CSV formula safety, media ranges, and icon guards.
* Add integration tests for `80x24` TUI parity, trust-gated notebooks, formatter sandbox limits, and theme validation.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
