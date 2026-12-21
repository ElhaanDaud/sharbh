<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ab73-7e41-8397-00734169b853"
key = "t-crate-srx-mcp"
kind = "task"
title = "Implement srx-mcp manager and transactional SKILL.md installer"
status = "done"
priority = "p1"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["checkpoint-0c", "mcp"]

[ext]
checkpoint = "0C"
crates = ["srx-mcp"]
freeze = ["FF-035", "FF-036"]
milestone = "v0.1.0-alpha.3"
spec = "specs/agent.md"
```

# Implement srx-mcp manager and transactional SKILL.md installer

## Scope

Implement `McpManager`, `McpLinearPermit`, `SkillInstaller`, immutable CAS checks, and Zone 0 caps for `SkillRegistry` in `srx-mcp`.

## Acceptance Criteria

* Meet linked specification invariants with fail-closed defaults.
* Do not break the Cargo license allowlist or crate isolation checks.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for normal paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
