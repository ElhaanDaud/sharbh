<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-aa77-796c-9bb6-28f60e4f7b5c"
key = "t-cli-report-flow"
kind = "task"
title = "Wire srx report CLI to ReportEngine and AuditStore outbox"
status = "todo"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["cli", "report"]

[ext]
checkpoint = "0C"
crates = ["srx", "srx-kernel", "srx-sys", "srx-store"]
freeze = ["FF-062"]
milestone = "v0.1.0-alpha.3"
spec = "specs/surfaces.md"
```

# Wire srx report CLI to ReportEngine and AuditStore outbox

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
