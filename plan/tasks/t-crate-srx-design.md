<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4dcf-7dd6-b5b2-20bdf17551c5"
key = "t-crate-srx-design"
kind = "task"
title = "Implement srx-design overlays, workspace source-map inspect, and DOM scrubbing"
status = "done"
priority = "p1"
epic = "e-v02-browser-design"
depends_on = ["t-crate-srx-webview"]
labels = ["v0.2.0", "design", "webview"]

[ext]
checkpoint = "2B"
crates = ["srx-design", "srx-webview", "srx-editor"]
freeze = ["FF-098"]
milestone = "v0.2.0"
spec = "specs/surfaces.md"
```

# Implement srx-design overlays, workspace source-map inspect, and DOM scrubbing

## Scope

Create the `srx-design` crate for Design Mode overlays, source-map inspection, and DOM secret scrubbing.

* Implement Design Mode overlay modes (`A`, `G`, and `D`) over `srx-webview` (`FF-098`).
* Resolve source-map paths strictly inside the active workspace root.
* Strip raw DOM secrets with `SecretMatcher` before data returns to agent prompts.

## Acceptance Criteria

* Reject path traversal and symlink escapes during source-map lookup.
* Zero raw cookies, tokens, or password input values cross the IPC boundary back to `srx-agent`.
* Keep `srx-design` isolated from `srxd` and `srx-ui` WebView dependencies.

## Extensive Verification Plan

* Add unit tests for overlay state transitions, source-map confinement, and DOM secret redaction.
* Add integration tests for end-to-end element selection to `srx-editor` source navigation.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
