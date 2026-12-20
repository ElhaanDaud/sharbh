# LangGraph / DeepAgents / DBOS

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [langchain-ai/langgraph](https://github.com/langchain-ai/langgraph)
* **Access & License:** Core libraries **MIT / Apache-2.0** (`langgraph`, `deepagents`, `deepagentsjs`, `dbos-transact-*`); **LangGraph Platform / Cloud** and **DBOS Conductor** are **Proprietary**
* **Language / Stack:** **Python / TypeScript / Java** (PostgreSQL required for DBOS; no official Rust SDK verified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LangGraph / DeepAgents / DBOS**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langchain-ai/langgraph` | SPDX `MIT` | release `1.3.5` | stars `46,536` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **LangGraph:** Stateful cyclic graph runtime with step checkpointing, time-travel replay, and human-in-the-loop interrupts.
* **LangChain DeepAgents:** Layers explicit TODO planning, virtual filesystem context offloading, and isolated subagent delegation over LangGraph.
* **DBOS:** Daemonless durable execution checkpointing workflow steps directly inside database transactions without an external orchestration server.

---

## Architectural Trade-offs & Limitations

* **Non-Rust runtimes & Postgres/cloud tax:** Require Python/TS/Java runtimes, Postgres (DBOS), or proprietary LangGraph Platform servers for durable persistence.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated three foundational ideas: **cyclic checkpoint graphs**, **filesystem context offloading + isolated subagents**, and **daemonless transactional step durability**.

### How Sharbh Outperforms or Uses It
* **Native transactional SQLite checkpoints in `srx-kernel` (`Supersede`):** Applies DBOS-style daemonless step checkpointing directly over `srx-kernel.db` (`rusqlite`), pairing `idempotency_key` + `request_sha256`, resumable `psychoscript` `toBytes` snapshots, and virtual-filesystem context offloading in pure Rust—zero Python/TS runtime, zero Postgres daemon, zero proprietary platform tier.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Postgres or a proprietary cloud orchestrator to resume paused local agent workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
