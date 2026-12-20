# LangGraph / DeepAgents / DBOS

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [langchain-ai/langgraph](https://github.com/langchain-ai/langgraph) | [dbos-inc/dbos-transact-py](https://github.com/dbos-inc/dbos-transact-py) | [LangGraph Docs](https://langchain-ai.github.io/langgraph/)
* **Access & License:** Core libraries **MIT / Apache-2.0** (`langgraph`, `deepagents`, `deepagentsjs`, `dbos-transact-*`); **LangGraph Platform / Cloud** and **DBOS Conductor** are **Proprietary**
* **Language / Stack:** **Python / TypeScript / Java** (PostgreSQL required for DBOS; no official Rust SDK verified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LangGraph / DeepAgents / DBOS**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langchain-ai/langgraph` | SPDX `MIT` | release `1.3.5` | stars `46,536` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `langgraph dev` / `dbos` CLIs launch local dev servers and workflow migrations. |
| **TUI** | None | No terminal ADE interface ships. |
| **Desktop GUI** | Indirect | LangGraph Studio offers a desktop/web visual graph inspector tied to LangSmith. |
| **IDE** | None | Backend orchestration libraries only. |
| **Web** | Full | LangGraph Platform / Cloud and DBOS Conductor host graph visualizers, traces, and cron controls. |
| **Mobile** | None | API-only backend consumers. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cyclic stateful graphs (`langgraph 1.3.5`):** Models nodes, conditional edges, shared typed state channels, subgraphs, and human-in-the-loop `interrupt()` checkpoints across Python and JS/TS.
* **PostgreSQL durable execution (`DBOS`):** Persists workflow step outputs inside standard PostgreSQL transactions so crashed workers resume automatically without re-running completed paid LLM calls.
* **DeepAgents harness:** Higher-level LangChain layer adding planning lists, virtual filesystem tools, and subagent delegation atop LangGraph.
* **Open-core split:** Proprietary LangGraph Platform/Cloud and DBOS Conductor gate managed scaling, multi-tenant queues, and enterprise dashboards.

---

## Core Concepts and Technical Mechanisms

* **Cyclic graph state machine:** Moves beyond linear prompt chains to support explicit retry loops, reflection edges, parallel fan-out, and resumeable interrupts.
* **Step-level durability (`DBOS`):** Wraps every non-deterministic tool or LLM call in a checkpointed database row, giving crash-proof replay semantics without a separate Temporal cluster.
* **Time-travel debugging:** Replays or forks execution directly from any saved checkpoint ID during failure triage.

```mermaid
flowchart LR
    State["Typed Graph State"] --> Graph["LangGraph Nodes + Conditional Edges (Python / TS)"]
    Graph --> Loop["Cyclic Retry / Human Interrupt()"]
    Graph --> Dbos["DBOS Transaction Log (PostgreSQL)"]
    Dbos --> Resume["Crash-Safe Resume / Time-Travel Fork"]
    Graph -. "Proprietary upsell" .-> Cloud["LangGraph Platform / DBOS Conductor"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and velocity:** `46,536` GitHub stars (`langchain-ai/langgraph`, release `1.3.5`, pushed `2026-12-20`).
* **Runtime footprint vs. `srx-kernel`:** Python/Node.js + PostgreSQL server stack far exceeds Sharbh's `<50 MB` single-writer SQLite `srxd` daemon (`Unmeasured` head-to-head).
* **Checkpoint write amplification:** Heavy serialized graph state checkpoints grow quickly on long coding loops (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No OS sandbox or `Cedar` plane:** Graph nodes execute Python/TS tool functions directly with host privileges unless isolated externally.
* **PostgreSQL operational dependency (`DBOS`):** Requires running and maintaining a Postgres instance for solo local workflows.
* **Open-core cloud lock-in:** Managed LangGraph Platform/Cloud and DBOS Conductor gate production observability and HA orchestration behind proprietary plans.
* **Audit/rollback confusion:** Time-traveling graph state must never rewind append-only security audit logs or spend circuit breakers.

---

## Architectural Trade-offs and Limitations

* **Zero official Rust SDK:** Cannot embed natively inside pure-Rust `srxd` without spinning Python/Node IPC sidecars.
* **Heavy LangChain abstraction sprawl:** Broad connector trees inflate upgrade churn and supply-chain surface.
* **No VCS/worktree binding:** Checkpoints JSON state blobs rather than atomic CoW Git worktrees + `ChangeId` manifests.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven cyclic graph execution, human-in-the-loop `interrupt()` pauses, and crash-safe step checkpointing (`DBOS`) preventing wasted LLM retries.

### How Sharbh Outperforms or Uses It

* **Pure-Rust durable Task DAG IR (`srx-kernel`):** Delivers crash-safe single-lease step execution, retries, interrupts, and resume directly over single-writer SQLite WAL (`srx-kernel.db`) — zero Python, Node.js, or PostgreSQL required (`ADR-0001`, `ADR-0003`, `FF-ORC-001`).
* **Two-phase `HolisticCheckpoint`:** Binds graph state atomically to CoW Git worktrees and `ChangeId` while keeping `srx-audit.db` and circuit breakers strictly append-only (`ADR-0004`, `ADR-0007`).
* **Zero open-core upsell:** Full orchestration, tracing, and `Cedar` governance ship under `MIT` (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require PostgreSQL, Python, or Node.js for durable local agent workflows.
* Never gate HA orchestration or tracing behind proprietary cloud platforms.
* Never rewind append-only security ledgers or spend breakers during time-travel forks.

---

## Primary Sources

* [langchain-ai/langgraph Repository (`MIT`)](https://github.com/langchain-ai/langgraph)
* [LangGraph Documentation](https://langchain-ai.github.io/langgraph/)
* [DBOS Official Site](https://www.dbos.dev)
* [Temporal Dossier](../temporal/README.md)

---

## Cross-References

* [Temporal Dossier](../temporal/README.md)
* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
