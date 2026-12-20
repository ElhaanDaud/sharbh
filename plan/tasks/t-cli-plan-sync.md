<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-aab7-74c2-b52d-bb1fa1741398"
key = "t-cli-plan-sync"
kind = "task"
title = "Wire srx plan check Tarjan cycle validation and srx plan sync"
status = "done"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["cli", "plan"]

[ext]
checkpoint = "0C"
crates = ["srx", "srx-kernel"]
freeze = ["FF-126", "FF-128"]
milestone = "v0.1.0-alpha.3"
spec = "features/plan.md"
```

# Wire srx plan check Tarjan cycle validation and srx plan sync

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
