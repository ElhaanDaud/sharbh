<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-a8d7-7b7f-a3b8-e90c598ece61"
key = "t-cp0a-foundation"
kind = "task"
title = "Implement Checkpoint 0A kernel, proto, policy, sys, and store"
status = "done"
priority = "p0"
epic = "e-cp0a-kernel"
labels = ["checkpoint-0a", "kernel"]

[ext]
checkpoint = "0A"
crates = ["srx-proto-sys", "srx-proto", "srx-policy", "srx-sys", "srx-kernel", "srx-store"]
freeze = ["FF-016", "FF-021"]
milestone = "v0.1.0-alpha.1"
spec = "specs/kernel.md"
```

# Implement Checkpoint 0A kernel, proto, policy, sys, and store

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
