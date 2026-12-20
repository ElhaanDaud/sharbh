<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-acf9-7bdc-af2c-51176eb3e32a"
key = "t-crate-srx-mobile-relay"
kind = "task"
title = "Implement srx-relay and srx-mobile E2EE companion"
status = "backlog"
priority = "p1"
epic = "e-cp0e-mobile"
depends_on = ["t-crate-srx-ui"]
labels = ["checkpoint-0e", "mobile", "relay"]

[ext]
checkpoint = "0E"
crates = ["srx-relay", "srx-mobile"]
freeze = ["FF-065"]
milestone = "v0.1.0-rc.1"
spec = "specs/surfaces.md"
```

# Implement srx-relay and srx-mobile E2EE companion

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
