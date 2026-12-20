# Graphiti (`getzep/graphiti`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [getzep/graphiti](https://github.com/getzep/graphiti)
* **Access & License:** Open-source, **`Apache-2.0`** (active open-source successor to deprecated `getzep/zep` CE)
* **Language / Stack:** **Python** (`graphiti-core`) + external graph database (**Neo4j**, **FalkorDB**, or **Amazon Neptune**) + built-in **MCP server**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Graphiti** (`getzep/graphiti`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getzep/graphiti` | SPDX `Apache-2.0` | release `v1.0.1` | stars `33,689` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Graphiti (`getzep/graphiti`, `v1.0.1`) is Zep's active `Apache-2.0` framework for building real-time **bi-temporal knowledge graphs** for AI agents—tracking both real-world validity windows and system ingestion timestamps so stale facts invalidate cleanly without deleting audit history.

* **Bi-temporal edge model:** Stamps every graph relationship with `Valid Time` (when the fact was true in reality) and `Transaction/Ingestion Time` (when the agent learned it).
* **Non-destructive fact invalidation:** When incoming episodes contradict older facts, Graphiti closes the old edge's validity interval rather than overwriting or deleting historical state.
* **Three pluggable graph backends:** Supports **FalkorDB** (Redis-backed low-latency graph), **Neo4j** (industry property graph), and **Amazon Neptune** (managed cloud graph).
* **Hybrid ranked retrieval:** Combines **vector similarity**, **full-text search**, and **graph traversal** inside one ranked query without LLM-in-the-loop reranking calls.
* **Incremental episode ingestion:** Updates subgraphs dynamically per incoming message or artifact instead of rebuilding batch GraphRAG summaries offline.
* **Reference MCP server:** Exposes multi-tenant temporal memory read/write tools natively to `Claude Desktop`, `Cursor`, and MCP-compliant coding agents.
* **Multi-tenant namespace isolation:** Separates group/project memories cleanly inside shared graph deployments.
* **Active Zep CE replacement:** Replaced deprecated `getzep/zep` CE (discontinued April 2025) as Zep's sole active open-source memory engine.
* **Pluggable LLM & embedder clients:** Configures extraction and embedding models across OpenAI, Anthropic, Gemini, Azure, and local OpenAI-compatible servers.
* **Python `graphiti-core` library:** Ships cleanly packaged async Python APIs decoupled from commercial Zep Cloud / Konig SaaS.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Partial / MCP | Python server launcher and reference MCP server entrypoints. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | Graph inspection uses external DB UIs (Neo4j Browser / FalkorDB). |
| IDE | MCP target | Plugs into `Claude Desktop`, `Cursor`, and MCP-capable editors. |
| Web | External DB UI | Commercial SaaS console lives in proprietary Zep Cloud. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Database backend env vars:** `NEO4J_URI` / `NEO4J_USER` / `NEO4J_PASSWORD`, FalkorDB connection URLs, or Neptune IAM configs.
* **Model & MCP vars:** `OPENAI_API_KEY` (or compatible base URL) and group/tenant IDs scoping MCP memory reads/writes.
* **Deployment note:** Typically deployed via Docker Compose pairing Python MCP server + `FalkorDB` or `Neo4j`.

---

## Architecture

```mermaid
flowchart LR
    Agent["Sharbh srx-mcp (Opt-In Interop)"] --> MCP["Graphiti MCP Server (Python v1.0.1)"]
    MCP --> Core["graphiti-core (Bi-Temporal Extraction)"]
    Core --> Hybrid["Hybrid Retrieval (Vector + FTS + Graph)"]
    Core --> DB["FalkorDB / Neo4j / Amazon Neptune"]
    Old["Deprecated getzep/zep CE"] -. "Replaced Apr 2025" .-> Core
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v1.0.1` carries `33,689` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** Zep publishes LongMemEval/DMR memory accuracy comparisons for Zep/Graphiti externally, while Sharbh records zero solo-laptop RSS advantage over SQLite (`unmeasured` local idle RAM for Docker + FalkorDB/Neo4j stack vs. `<50 MB` `srxd`).
* **Hybrid retrieval count:** Merges `3` retrieval signals (`vector`, `full-text`, `graph traversal`) without an extra LLM rerank call.

---

## Architectural Trade-offs, Security & User Pain Points

* **External graph DB + Python requirement:** Operating `Neo4j`, `FalkorDB`, or `Neptune` plus a Python server adds heavy memory, Docker, and ops burden on solo laptops.
* **High ingestion LLM token cost:** Extracting entities, edges, and contradiction checks calls an LLM on every ingested episode.
* **Eventual extraction latency:** Asynchronous episode ingestion introduces delay before new repo decisions appear in retrieval queries.
* **Indirect memory poisoning risk:** Retrieved temporal edges derived from untrusted PRs/issues require low `TrustRank` labeling before entering agent context.
* **No native Git `ChangeId` binding:** Models conversational/episode timestamps rather than atomic Git worktrees or `HolisticCheckpoint` snapshots.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong `Apache-2.0` bi-temporal invalidation model solving contradictory stale-fact memory across long-running multi-session agents.
* Zero-LLM-rerank hybrid retrieval combining vector, full-text, and graph traversal cleanly.

### How Sharbh Outperforms or Uses It

* **Opt-in external MCP `Interop`:** Teams already operating `Neo4j`/`FalkorDB` + Graphiti attach it externally via `rmcp` / `srx-mcp` with `TrustRank` labeling on returned edges.
* **Zero-daemon SQLite default:** Solo Sharbh installs run bi-temporal validity columns (`valid_from`, `invalid_at`, `ChangeId`) directly inside `srx-index.db` with zero Python or external graph DB.
* **No LLM cost for code facts:** Deterministic `tree-sitter` / `SCIP` symbol updates never burn extraction tokens.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring `Neo4j`, `FalkorDB`, or a Python daemon for single-developer local coding memory.
* Calling LLMs on every code edit to maintain stale-prone external entity graphs.

---

## Primary Sources

* [getzep/graphiti GitHub repository](https://github.com/getzep/graphiti)
* [Zep official Graphiti documentation](https://help.getzep.com/graphiti/getting-started/overview)
* [Zep paper: Temporal Knowledge Graph Architecture for Agent Memory (arXiv)](https://arxiv.org/abs/2501.13956)
* [FalkorDB Graphiti integration guide](https://www.falkordb.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Zep CE Dossier](../zep-ce/README.md)
* [Cognee Dossier](../cognee/README.md)
* [Design Directory Index](../README.md)
