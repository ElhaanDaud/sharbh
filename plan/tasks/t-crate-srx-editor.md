<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ac70-761d-92ec-d80dd7b29673"
key = "t-crate-srx-editor"
kind = "task"
title = "Implement srx-editor rope buffer, diff, TokenStore, and search"
status = "backlog"
priority = "p1"
epic = "e-cp0d-desktop"
depends_on = ["t-crate-srx-vcs"]
labels = ["checkpoint-0d", "editor"]

[ext]
checkpoint = "0D"
crates = ["srx-editor"]
freeze = ["FF-041", "FF-042", "FF-043"]
milestone = "v0.1.0-beta.1"
spec = "features/editor.md"
```

# Implement srx-editor rope buffer, diff, TokenStore, and search

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
