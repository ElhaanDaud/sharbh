# LangGraph / DeepAgents / DBOS

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [langchain-ai/langgraph](https://github.com/langchain-ai/langgraph) | [dbos-inc/dbos-transact-py](https://github.com/dbos-inc/dbos-transact-py) | [LangGraph Docs](https://langchain-ai.github.io/langgraph/)
* **Access & License:** Core libraries **MIT / Apache-2.0** (`langgraph`, `deepagents`, `deepagentsjs`, `dbos-transact-*`); **LangGraph Platform / Cloud** and **DBOS Conductor** are **Proprietary**
* **Language / Stack:** **Python / TypeScript / Java** (PostgreSQL required for DBOS; no official Rust SDK verified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LangGraph / DeepAgents / DBOS**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langchain-ai/langgraph` | SPDX `MIT` | release `1.3.5` | stars `46,592` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

* **Cyclic state graphs:** `StateGraph` models agent workflows as explicit nodes and edges over a `TypedDict` state schema rather than linear chains.
* **Virtual boundary nodes:** Graphs route control from `START` through registered `add_node` callables and `add_edge` transitions to `END`.
* **Dynamic fan-out and dispatch:** `Send` dispatches parallel worker tasks across dynamic lists, while `Command` updates state and selects the next node.
* **Thread-scoped checkpoints:** `MemorySaver` and `PostgresSaver` (`langgraph.checkpoint.postgres`) save super-step snapshots keyed by `thread_id` so multi-turn conversations persist across requests.
* **Human-in-the-loop pauses:** `interrupt()` halts graph execution at review points and wakes up when a caller passes a `Command` resume payload.
* **Time-travel replay:** Operators inspect checkpoint history by `thread_id` and fork execution from an earlier snapshot to test fixes.
* **Project configuration manifest:** `langgraph.json` declares graph entrypoints, environment variables, and Python or TypeScript dependencies for `langgraph dev` and LangGraph Studio.
* **DeepAgents harness layer:** `deepagents` and `deepagentsjs` expose `create_deep_agent` to bundle task lists, virtual filesystem tools, and subagent delegation.
* **Tool approval policies:** `create_deep_agent` accepts `interrupt_on` rules so sensitive tool calls pause for human review before execution.
* **DBOS durable transactions:** `dbos-transact-py` and `langgraph-dbos` wrap execution with `@DBOS.workflow` and `@DBOS.step` decorators backed by PostgreSQL.
* **Crash-safe step recovery:** `DBOS` records each `DBOS.step` output in PostgreSQL so restarted `dbos` workers skip completed LLM calls without Temporal.

```mermaid
flowchart LR
    State["Typed Graph State"] --> Graph["LangGraph Nodes + Conditional Edges (Python / TS)"]
    Graph --> Loop["Cyclic Retry / Human Interrupt()"]
    Graph --> Dbos["DBOS Transaction Log (PostgreSQL)"]
    Dbos --> Resume["Crash-Safe Resume / Time-Travel Fork"]
    Graph -. "Proprietary upsell" .-> Cloud["LangGraph Platform / DBOS Conductor"]
```

---

## Release Notes and Evolution

* **Core release line (`langchain-ai/langgraph`, `1.3.5`, pushed `2026-12-20`):** LangGraph ships cyclic stateful graphs, typed state channels, subgraphs, and human-in-the-loop `interrupt()` checkpoints under `MIT` across Python and JS/TS.
* **Durable companion (`DBOS`):** `dbos-transact-*` packages persist workflow step outputs inside standard PostgreSQL transactions so crashed workers resume without repeating completed LLM calls.
* **DeepAgents layer:** A higher-level harness adds planning lists, virtual filesystem tools, and subagent delegation atop LangGraph.
* **Open-core split:** Proprietary **LangGraph Platform / Cloud** and **DBOS Conductor** carry managed scaling, multi-tenant queues, and enterprise dashboards.
* **Release-history note:** Detailed per-minor changelog diffs before `1.3.5` are unverified in local cache; verified snapshot tracks `langchain-ai/langgraph` (`46,536` stars).

---

## Settings, Configuration, and Feature Matrix

| Mechanism / Control | Layer | Default / Behavior | Sharbh Mapping (`srx-kernel`) |
| --- | --- | --- | --- |
| Cyclic graph + edges | `langgraph 1.3.5` | Typed state channels + subgraphs | Durable Task DAG IR (`FF-ORC-001`) |
| Human `interrupt()` | `langgraph 1.3.5` | Pause and resume at checkpoint ID | Interactive `srx-kernel` pause node |
| Step transaction log | `DBOS` (`dbos-transact-*`) | Requires PostgreSQL instance | Single-writer SQLite WAL (`srx-kernel.db`) |
| Time-travel fork | Checkpoint store | Replay or fork from saved ID | Two-phase `HolisticCheckpoint` (`ADR-0004`) |
| `langgraph dev` / `dbos` | Local CLIs | Dev server and schema migrations | Native `srx` CLI and `srxd` daemon |
| DeepAgents harness | Higher-level layer | Plan lists + virtual FS + subagents | `srx-flow` + CoW worktrees (`ADR-0001`) |
| Platform / Conductor | Open-core cloud | Proprietary dashboards + HA queues | Local-first `MIT` stack (`ADR-0008`) |

* **Language boundary:** Core libraries support Python, TypeScript, and Java; no official Rust SDK is verified in this dossier.
* **Checkpoint persistence:** LangGraph serializes JSON state blobs, whereas `DBOS` binds step durability to PostgreSQL transactions.

---

## Developer Workflow Analysis

1. **Graph definition:** A developer declares typed state channels, agent/tool nodes, conditional retry edges, and `interrupt()` pause points in Python or TypeScript.
2. **Local server launch:** The team runs `langgraph dev` or `dbos` migrations against a local PostgreSQL instance.
3. **Durable step execution:** Each non-deterministic tool or LLM step commits its output row so restarts skip already completed calls.
4. **Human review and resume:** At an `interrupt()` node, an operator inspects LangGraph Studio or web traces and approves continuation.
5. **Failure triage:** Engineers time-travel or fork from an earlier checkpoint ID to test fixes without rerunning earlier steps.
6. **Production scaling:** Managed deployments move to proprietary LangGraph Platform / Cloud or DBOS Conductor.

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

## SWOT Analysis

* **Strengths:** Mature cyclic graph semantics, `interrupt()` pauses, crash-safe `DBOS` step durability, time-travel forks, and `46,536` stars on `langchain-ai/langgraph` (`MIT`).
* **Weaknesses:** No official Rust SDK, PostgreSQL dependency for `DBOS`, heavy LangChain connector churn, and JSON-only checkpoints without Git worktree binding.
* **Opportunities:** Validates step-level durability and time-travel triage patterns for Sharbh's pure-Rust SQLite WAL kernel (`srx-kernel`).
* **Threats:** Open-core pressure pulls enterprise observability, queues, and scaling toward proprietary cloud plans (`LangGraph Platform`, `DBOS Conductor`).

---

## Competitive Positioning and TCO

| Dimension | LangGraph / DeepAgents / DBOS | Sharbh `srx-kernel` Target |
| --- | --- | --- |
| Core runtime | Python / TS / Java + Postgres | Pure Rust + single-writer SQLite WAL |
| Local setup cost | Runtime venv + Postgres server | Single `srxd` binary (`<50 MB` target) |
| Worktree binding | JSON state blobs only | CoW Git worktree + `ChangeId` manifest |
| Sandbox / policy | External host isolation required | `Cedar` + OS sandbox (`ADR-0005`, `ADR-0007`) |
| Audit separation | Checkpoints risk rewinding state | Append-only `srx-audit.db` + breakers |
| Enterprise plane | Proprietary Cloud / Conductor | Full `MIT` local-first stack |

* **Infrastructure TCO:** Replacing Python/Node.js sidecars and PostgreSQL with single-writer SQLite WAL cuts solo-developer ops cost and container sprawl.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Workflow engineer:** Wants cyclic retry loops and explicit `interrupt()` checkpoints without building ad-hoc state machines.
* **Reliability engineer:** Wants crashed multi-step LLM runs to resume without paying twice for completed steps.
* **Solo IDE builder:** Wants durable local execution without operating PostgreSQL or Python/Node sidecars.
* **Switching costs:** High for teams with large Python/JS LangChain connector graphs; low for greenfield ADE workflows written against `srx-kernel`'s Task DAG IR.

---

## STRIDE Threat Model

| Category | Risk in LangGraph / DBOS | Mitigation in Sharbh (`srx-kernel`) |
| --- | --- | --- |
| **Spoofing** | External clients invoke `langgraph dev` without cap token | Partitioned UDS + capability tokens (`ADR-0005`) |
| **Tampering** | Time-travel fork rewinds audit logs or spend limits | Keep `srx-audit.db` and breakers strictly append-only |
| **Repudiation** | Unlogged human approval across `interrupt()` resumes | Sign approvals and transitions into `srx-audit.db` |
| **Information Disclosure** | Unconfined Python/TS tool reads host secrets | Execute tools inside OS sandbox + `WASI 0.3` (`ADR-0007`) |
| **Denial of Service** | Unbounded cyclic retries burn API budget | SQLite-backed fault and budget circuit breakers |
| **Elevation of Privilege** | Graph node executes arbitrary host privileges | Gate every tool call with `Cedar` `AgentPolicyGate` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| PostgreSQL unavailable locally | `DBOS` workflows cannot start | Medium | Connection error at boot | Use embedded single-writer SQLite WAL |
| Cyclic loop stalls on error | Repeated paid LLM retries | High | Identical fault signature | Persistent retry, stall, and spend breakers |
| State blob bloat | Heavy checkpoint write amplification | Medium | Slow SQLite/DB commit times | CAS artifact pointers inside `HolisticCheckpoint` |
| Fork rewinds safety ledger | Lost audit or reset spend cap | High | Ledger mismatch after fork | Separate mutable DAG state from `srx-audit.db` |
| Python/JS sidecar crash | Orphaned IDE workflow state | Medium | IPC heartbeat timeout | Pure-Rust in-daemon `srx-kernel` execution |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python, TypeScript, and Java AI engineers plus platform teams who need stateful retry loops, `interrupt()` pauses, and crash-safe LLM workflows. |
| **Positioning & Messaging** | Frames cyclic graph orchestration (`langgraph 1.3.5`) and PostgreSQL step transactions (`DBOS`) as durable alternatives to linear prompt chains and Temporal clusters. |
| **Distribution & Acquisition Channels** | Driven by `46,592` GitHub stars on `langchain-ai/langgraph`, PyPI and npm package installs, LangGraph Studio visual traces, and `langgraph dev` / `dbos` CLIs. |
| **Pricing, Packaging & Monetization** | Open-core split: core libraries ship under `MIT` and `Apache-2.0`, while LangGraph Platform / Cloud and DBOS Conductor remain proprietary with `Undisclosed` pricing. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via free OSS graphs and local Postgres setups expands into paid managed scaling, multi-tenant queues, and enterprise web dashboards. |
| **Ecosystem, Partnerships & Moats** | Deep LangChain and DeepAgents connector ecosystem plus LangSmith Studio trace lock-in across Python and JS/TS teams; zero official Rust SDK exists. |
| **Retention, Expansion & Risks** | High graph-rewrite cost retains teams, while open-core cloud lock-in, PostgreSQL ops burden, and absent `Cedar`/OS sandboxes push privacy-first builders away. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target solo IDE builders and security teams blocked by Python/Node sidecars. Win teams hit by PostgreSQL ops for `DBOS` or `LangGraph Platform` cloud gates.
* **Migration and proof-of-value motion:** Port cyclic `interrupt()` graphs into pure-Rust `srx-kernel` (`FF-ORC-001`, `ADR-0001`, `ADR-0003`) over `srx-kernel.db` SQLite WAL. Bind states to `HolisticCheckpoint` (`ADR-0004`) CoW worktrees with zero external DB ops.
* **Counter-messaging:** Ship multi-surface orchestration, `Cedar` `AgentPolicyGate` (`ADR-0005`), and `WASI 0.3` sandboxes (`ADR-0007`). Keep append-only `srx-audit.db` ledgers under `MIT` (`ADR-0002`, `ADR-0008`) without open-core paywalls.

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
