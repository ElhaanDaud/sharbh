# Temporal (`temporalio/temporal`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [temporalio/temporal](https://github.com/temporalio/temporal)
* **Access & License:** Open-source, **MIT** (server and SDKs including Rust `sdk-core`)
* **Language / Stack:** **Go** cluster server + Rust `sdk-core` (`temporalio/sdk-core`) + polyglot SDKs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Temporal** (`temporalio/temporal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `temporalio/temporal` | SPDX `MIT` | release `v1.33.0` | stars `25,171` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Temporal provides distributed durable execution with deterministic workflow replay, timers, retries, signals, and crash recovery suited for long-running enterprise agent fleets.

---

## Architectural Trade-offs & Limitations

* **Heavy server footprint:** Requires deploying external Temporal server services plus PostgreSQL/Cassandra/MySQL—violating Sharbh's zero-daemon local-first laptop target.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature MIT-licensed distributed replay engine with an official Rust `sdk-core` for team-scale headless workflows.

### How Sharbh Outperforms or Uses It
* **Optional external team backend only (`Interop`):** Local solo workflows run purely on transactional SQLite checkpoints in `srx-kernel.db` with zero external services. Teams bursting headless multi-day agent jobs onto clusters can plug Temporal in behind Sharbh's `WorkflowRunner` trait inside `srx-cluster` (`cargo tree` isolated from `srxd`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never forces Temporal server or Postgres/Cassandra deployment for single-developer local execution.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
