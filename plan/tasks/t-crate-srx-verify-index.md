<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-ad3a-70be-9a6b-acb97f4ccc89"
key = "t-crate-srx-verify-index"
kind = "task"
title = "Implement srx-index, srx-verify, and srx-oracle GA lanes"
status = "backlog"
priority = "p1"
epic = "e-cp0f-verify"
depends_on = ["t-crate-srx-agent", "t-crate-srx-vcs"]
labels = ["checkpoint-0f", "verify", "index"]

[ext]
checkpoint = "0F"
crates = ["srx-index", "srx-index-sys", "srx-onnx", "srx-verify", "srx-oracle"]
freeze = ["FF-017", "FF-040"]
milestone = "v0.1.0"
spec = "specs/verify.md"
```

# Implement srx-index, srx-verify, and srx-oracle GA lanes

## Scope

Implement the pure-Rust change for this backlog item.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for happy paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
