<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a2982b-4e71-77d8-a961-65fba56b1c53"
key = "t-crate-srx-dream"
kind = "task"
title = "Implement srx-dream offline self-refine worker with Bucket D admission gates"
status = "todo"
priority = "p1"
epic = "e-v02-bots-dream"
depends_on = ["t-crate-srx-verify-index", "t-v02-schema-v2-loop"]
labels = ["v0.2.0", "dream", "verify"]

[ext]
checkpoint = "2C"
crates = ["srx-dream", "srx-verify", "srx-oracle", "srx-agent"]
freeze = ["FF-040"]
milestone = "v0.2.0"
spec = "specs/verify.md"
```

# Implement srx-dream offline self-refine worker with Bucket D admission gates

## Scope

Create the `srx-dream` offline self-refine worker backed by `srx-verify` and `srx-oracle` (`FF-040`).

* Coordinate bounded offline candidate generation and evaluation under strict token and wall-time caps.
* Admit candidates only through deterministic `Bucket D` verification gates and oracle receipts.
* Preserve `V-INV-08` isolation so `srx-verify` never depends on `srx-oracle` or `srx-dream`.

## Acceptance Criteria

* Enforce fail-closed budget caps and stop on stall limits without silent escalation.
* Never leak raw model prompts into verification bundles or oracle receipts.
* Keep `srx-dream` strictly offline in `AirgapLocal` mode with zero background egress.

## Extensive Verification Plan

* Add unit tests for budget exhaustion, stall detection, determinism checks, and redaction guards.
* Add integration tests for end-to-end propose-verify-oracle loops and crash-safe receipt recovery.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo tree` isolation checks.
