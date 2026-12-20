<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ab38-71e0-b1c6-64ec5940d590"
key = "t-crate-srx-llm"
kind = "task"
title = "Implement bounded srx-llm router and quota tracker"
status = "done"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["checkpoint-0c", "llm"]

[ext]
checkpoint = "0C"
crates = ["srx-llm"]
freeze = ["FF-031", "FF-038"]
milestone = "v0.1.0-alpha.3"
spec = "specs/agent.md"
```

# Implement bounded srx-llm router and quota tracker

## Scope

Implement the pure-Rust quota tracker, fallback router, and CLI for `srx-llm`.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Pass the Cargo license allowlist and crate isolation checks.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for normal paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
