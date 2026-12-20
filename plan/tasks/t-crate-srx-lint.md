<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-abae-761b-9d59-70703df865ee"
key = "t-crate-srx-lint"
kind = "task"
title = "Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint"
status = "todo"
priority = "p1"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["checkpoint-0c", "lint"]

[ext]
checkpoint = "0C"
crates = ["srx-lint"]
freeze = ["FF-057"]
milestone = "v0.1.0-alpha.3"
spec = "specs/verify.md"
```

# Implement pure-Rust ASD-STE100 Issue 9 linter in srx-lint

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
