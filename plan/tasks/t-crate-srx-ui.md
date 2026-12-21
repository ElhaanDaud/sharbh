<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-acad-774c-b924-34f81fcbfdf9"
key = "t-crate-srx-ui"
kind = "task"
title = "Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive"
status = "backlog"
priority = "p1"
epic = "e-cp0d-desktop"
depends_on = ["t-crate-srx-editor", "t-crate-srx-tui"]
labels = ["checkpoint-0d", "ui"]

[ext]
checkpoint = "0D"
crates = ["srx-icons", "srx-kit", "srx-ui", "srx-drive"]
freeze = ["FF-053", "FF-058"]
milestone = "v0.1.0-alpha.1"
spec = "specs/surfaces.md"
```

# Implement srx-ui gpui workbench, srx-kit, srx-icons, and srx-drive

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
