<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-abf0-7a73-a64a-b15071217234"
key = "t-crate-srx-agent"
kind = "task"
title = "Implement srx-agent loop, goal, btw, and compaction"
status = "todo"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-crate-srx-vcs", "t-crate-srx-llm", "t-crate-srx-mcp"]
labels = ["checkpoint-0c", "agent"]

[ext]
checkpoint = "0C"
crates = ["srx-agent"]
freeze = ["FF-019", "FF-023", "FF-024", "FF-026"]
milestone = "v0.1.0-alpha.3"
spec = "specs/agent.md"
```

# Implement srx-agent loop, goal, btw, and compaction

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
