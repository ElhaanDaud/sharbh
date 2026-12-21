<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-3003-7000-8000-000000001013"
key = "t-v10-soak-rss-harness"
kind = "task"
title = "Build deterministic multi-surface soak and RSS leak-slope harness"
status = "todo"
priority = "p2"
epic = "e-v10-ga-graduation"
depends_on = ["t-crate-srx-collab", "t-crate-srx-cluster-telemetry"]
labels = ["v1.0.0", "soak", "bench"]

[ext]
checkpoint = "10A"
crates = ["srxd", "srx-pty", "srx-agent", "srx-collab", "srx-xtask"]
milestone = "v1.0.0"
spec = "specs/surfaces.md"
```

# Build deterministic multi-surface soak and RSS leak-slope harness

## Scope

Implement the repeatable soak harness backing the `v1.0.0` `72 h` stability gate.

* Exercise `srxd`, `srx-pty`, `srx-agent`, and `srx-collab` under bounded synthetic load cycles.
* Measure RSS slope, descriptor counts, and `srx-audit.db` hash-chain continuity across cycles.

## Acceptance Criteria

* Fail the soak report when RSS slope exceeds the configured budget or any hash-chain check fails.
* Support a fast CI smoke mode and an extended `72 h` scheduled soak mode.

## Extensive Verification Plan

* Run fast smoke mode in automated tests and validate regression detection on injected leaks.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
