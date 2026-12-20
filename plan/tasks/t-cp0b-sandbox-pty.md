<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-aa00-72f4-9aee-40a501592439"
key = "t-cp0b-sandbox-pty"
kind = "task"
title = "Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI"
status = "done"
priority = "p0"
epic = "e-cp0b-runtime"
depends_on = ["t-cp0a-foundation"]
labels = ["checkpoint-0b", "sandbox", "pty"]

[ext]
checkpoint = "0B"
crates = ["srx-sandbox-sys", "srx-sandbox", "srx-pty-sys", "srx-pty", "srxd", "srx"]
freeze = ["FF-059", "FF-060", "FF-061", "FF-062"]
milestone = "v0.1.0-alpha.2"
spec = "specs/sandbox.md"
```

# Implement Checkpoint 0B sandbox, PTY, srxd daemon, and srx CLI

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
