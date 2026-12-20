<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ac2f-72fb-b714-1f29ad24af8d"
key = "t-crate-srx-tui"
kind = "task"
title = "Implement srx-tui workspace, srx mini, themes, and report composer"
status = "todo"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-crate-srx-agent"]
labels = ["checkpoint-0c", "tui"]

[ext]
checkpoint = "0C"
crates = ["srx-tui"]
freeze = ["FF-063", "FF-064"]
milestone = "v0.1.0-alpha.3"
spec = "specs/surfaces.md"
```

# Implement srx-tui workspace, srx mini, themes, and report composer

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
