<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-acad-774c-b924-34f81fcbfdf9"
key = "t-crate-srx-ui"
kind = "task"
title = "Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive"
status = "done"
priority = "p1"
epic = "e-cp0d-desktop"
depends_on = ["t-crate-srx-editor", "t-crate-srx-tui"]
labels = ["checkpoint-0d", "ui"]

[ext]
checkpoint = "0D"
crates = ["srx-icons", "srx-kit", "srx-ui", "srx-drive"]
freeze = ["FF-053", "FF-058", "FF-067", "FF-068"]
milestone = "v0.1.0-alpha.1"
spec = "specs/surfaces.md"
```

# Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive

## Scope

Add the headless workbench host, landmark focus ring, and live-region sanitizer.
Add pixel-diff heatmaps and `VER-SURF-55` latency checks across `srx-icons`, `srx-kit`, `srx-ui`, and `srx-drive`.
Keep `srx-kit` free of wall-clock calls.
Do not add external dependencies to any crate.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Enforce read-only guards on TV kiosks for `morph_workspace`, `cycle_focus_landmark`, and `DriveOpcode::MorphWorkspace`.
* Sanitize live-region text for ANSI escapes, secrets, control bytes, and bidi controls.
* Validate pixel-diff inputs before allocation. Emit an opaque heatmap with inclusive bounds.
* Keep all crates compliant with the Cargo license allowlist and isolation walls.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for normal paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo xtask gui` checks.
