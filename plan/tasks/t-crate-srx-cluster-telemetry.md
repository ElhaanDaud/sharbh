<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-2003-7000-8000-000000000413"
key = "t-crate-srx-cluster-telemetry"
kind = "task"
title = "Implement srx-cluster K8sJobTarget and local-first srx-telemetry OTLP/SARIF"
status = "todo"
priority = "p2"
epic = "e-v04-remote-cluster"
depends_on = ["t-crate-srx-remote"]
labels = ["v0.4.0", "cluster", "telemetry"]

[ext]
checkpoint = "4A"
crates = ["srx-cluster", "srx-telemetry"]
freeze = ["FF-114", "FF-115"]
milestone = "v0.4.0"
spec = "specs/compute.md"
```

# Implement srx-cluster K8sJobTarget and local-first srx-telemetry OTLP/SARIF

## Scope

Create `srx-cluster` for Kubernetes job scheduling and `srx-telemetry` for local-first OTLP and SARIF diagnostics.

* Implement `K8sJobTarget` with exact SPIFFE ID pinning and tenant cache isolation (`FF-114`).
* Implement pure-Rust local OTLP and SARIF rollup storage and exporters (`FF-115`).

## Acceptance Criteria

* Keep zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` crates outside `srx-cluster`.
* Ship zero phone-home telemetry enabled by default.
* Reject unpinned or mismatched SPIFFE identities before job dispatch.

## Extensive Verification Plan

* Add unit tests for SPIFFE exact matching, tenant cache partitioning, and SARIF/OTLP redaction.
* Verify dependency isolation with `cargo tree` checks across core crates.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
