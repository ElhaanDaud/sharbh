# Temporal (`temporalio/temporal`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [temporalio/temporal](https://github.com/temporalio/temporal) | [temporalio/sdk-core](https://github.com/temporalio/sdk-core) | [Temporal Docs](https://docs.temporal.io)
* **Access & License:** Open-source, **`MIT`** (server and polyglot SDKs including Rust `sdk-core`)
* **Language / Stack:** **Go** cluster server + **Rust** `sdk-core` (`temporalio/sdk-core`) + Go/Python/TS/Java/.NET/Rust SDKs; requires external SQL/Cassandra persistence for cluster deployments
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Temporal** (`temporalio/temporal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `temporalio/temporal` | SPDX `MIT` | release `v1.33.0` | stars `25,171` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `temporal` CLI starts local SQLite-backed dev servers, inspects histories, and signals workflows. |
| **TUI** | None | CLI output and Web UI only. |
| **Desktop GUI** | None | No standalone desktop ADE ships. |
| **IDE** | None | Used as an application orchestration runtime behind SDK workers. |
| **Web** | Full | Temporal Web UI renders event histories, retries, timers, signals, and pending activities. |
| **Mobile** | None | Backend workflow engine only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **2026 AI-workload features:** Expanded durable execution with large payload storage hooks, streaming workflow responses, execution history branching, and serverless worker support for multi-hour/multi-day AI agents.
* **Rust `sdk-core` engine:** Shared pure-Rust state machine (`temporalio/sdk-core`) drives Python, TypeScript, .NET, Ruby, and Rust SDKs consistently.
* **Determinism replay rule:** Workflow code must remain strictly deterministic during event-history replay; non-deterministic LLM/tool calls run strictly inside checkpointed `Activities`.
* **Local dev server:** `temporal server start-dev` runs single-process SQLite persistence for testing without Postgres/Cassandra clusters.

---

## Core Concepts and Technical Mechanisms

* **Event-sourced durable execution:** Records every activity result, timer, signal, and retry into an immutable workflow history so workers survive network drops, pod restarts, and multi-day human approvals transparently.
* **Automatic backoff & heartbeats:** Separates transient API outages (`429`/`5xx`) from non-retryable application errors with configurable exponential retry policies.
* **Signals & queries:** Lets humans or external webhooks pause, approve, redirect, or inspect running long-horizon agents cleanly.

```mermaid
flowchart LR
    Burst["srx-cluster Remote Fleet (Opt-In)"] --> Server["Temporal Server (Go, MIT, v1.33.0)"]
    Server --> Store["Postgres / Cassandra / Dev SQLite"]
    Server --> Core["temporalio/sdk-core (Rust)"]
    Core --> Wf["Deterministic Workflow Replay"]
    Core --> Act["Activities (LLM Calls / Tools / Retries)"]
    Server --> Ui["Temporal Web UI (Signals / History)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `25,171` GitHub stars (`temporalio/temporal`, release `v1.33.0`, pushed `2026-12-20`).
* **Cluster ops overhead vs. `srx-kernel`:** Production Go server + Postgres/Cassandra clusters exceed solo laptop budgets far beyond single-writer `srx-kernel.db` (`<50 MB` idle RSS; `Unmeasured` exact minimal cluster RSS).
* **Replay latency:** Event-history replay overhead scales with step count unless workflows compact periodically via `Continue-As-New` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Unencrypted payload history risk:** Default Temporal histories store activity inputs and outputs in plaintext inside server DBs unless teams deploy custom Payload Codec encryption (`DataConverter`).
* **Overkill for solo laptops:** Operating Go server + persistence + workers adds heavy ops burden when SQLite WAL handles single-user durability directly.
* **Determinism-violation footgun:** Accidental timestamps, random numbers, or direct I/O inside workflow functions break replay silently across deployments.
* **No ADE sandbox/policy layer:** Provides durable scheduling only — relies on external sandboxes, `Cedar` gates, and worktrees for coding safety.

---

## Architectural Trade-offs and Limitations

* **External cluster infrastructure:** Kept strictly outside solo local `srxd` binaries.
* **Separate workflow/activity programming model:** Higher learning curve than Sharbh's concise Task DAG IR nodes.
* **Missing VCS/worktree semantics:** Tracks abstract activity payloads instead of CoW Git worktrees and `ChangeId` provenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Gold-standard `MIT` durable execution engine for multi-day enterprise fleets with Rust `sdk-core`, history branching, and retry/signal guarantees.

### How Sharbh Outperforms or Uses It

* **Optional cluster-scale `Interop` (`srx-cluster`):** Teams running multi-node autonomous fleets can dispatch durable remote workflows onto existing Temporal clusters without embedding Temporal inside solo `srxd` (`ADR-0001`, `ADR-0006`, `FF-CLU-001`).
* **Zero-daemon local durability (`srx-kernel`):** Implements crash-safe single-lease Task DAG IR execution, retries, interrupts, and `HolisticCheckpoint` manifests directly in single-writer SQLite WAL for solo workstations (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Encrypted/redacted audit separation:** Keeps raw prompts and secrets off workflow histories via host egress proxies and append-only `srx-audit.db` (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require Go server clusters, Postgres, or Cassandra to run durable local agent workflows.
* Never store unencrypted API keys or raw sensitive prompts inside durable workflow histories.
* Never force `Continue-As-New` replay gymnastics onto simple local Task DAG authors.

---

## Primary Sources

* [temporalio/temporal Repository (`MIT`)](https://github.com/temporalio/temporal)
* [temporalio/sdk-core Repository (`MIT` Rust)](https://github.com/temporalio/sdk-core)
* [Temporal Official Documentation](https://docs.temporal.io)

---

## Cross-References

* [LangGraph / DeepAgents / DBOS Dossier](../langgraph-deepagents-dbos/README.md)
* [Agent Substrate Dossier](../agent-substrate/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
