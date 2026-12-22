# Graphiti (`getzep/graphiti`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [getzep/graphiti](https://github.com/getzep/graphiti)
* **Access & License:** Open-source, **`Apache-2.0`** (active open-source successor to deprecated `getzep/zep` CE)
* **Language / Stack:** **Python** (`graphiti-core`) + external graph database (**Neo4j**, **FalkorDB**, or **Amazon Neptune**) + built-in **MCP server**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Graphiti** (`getzep/graphiti`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getzep/graphiti` | SPDX `Apache-2.0` | release `v1.0.1` | stars `33,724` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python server launcher and reference `MCP` server entrypoints. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Graph views use external DB UIs (`Neo4j Browser` / `FalkorDB`). |
| **IDE** | Indirect | Connects to `Claude Desktop`, `Cursor`, and `MCP`-capable editors. |
| **Web** | Partial | Commercial SaaS console lives in proprietary Zep Cloud. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Database backend env vars:** `NEO4J_URI`, `NEO4J_USER`, `NEO4J_PASSWORD`, `FalkorDB` URLs, or `Neptune` IAM configs.
* **Model and `MCP` vars:** `OPENAI_API_KEY` (or compatible base URL) and group/tenant IDs scoping `MCP` reads and writes.
* **Deployment note:** Typically runs via Docker Compose pairing Python `MCP` server with `FalkorDB` or `Neo4j`.
* **Successor notice:** Replaced deprecated `getzep/zep` CE (discontinued April 2025) as Zep's active open-source memory engine.

---

## Core Concepts and Technical Mechanisms

Graphiti (`v1.0.1`, `Apache-2.0`) is Zep's active Python framework for real-time bi-temporal knowledge graphs that track both real-world validity windows and system ingestion timestamps so stale facts invalidate cleanly without deleting audit history.

* **Bi-temporal edge model:** Stamps every edge with `Valid Time` (reality interval) and `Transaction Time` (ingestion timestamp).
* **Non-destructive invalidation:** Closes an old edge's validity interval on contradiction instead of erasing historical state.
* **Three graph backends:** Supports `FalkorDB` (Redis-backed), `Neo4j` (property graph), and `Amazon Neptune` (managed cloud graph).
* **Hybrid ranked retrieval:** Merges `vector`, `full-text`, and `graph traversal` signals in one query without LLM rerank calls.
* **Incremental episodes:** Updates subgraphs per incoming message or artifact instead of rebuilding batch `GraphRAG` summaries.
* **Built-in `MCP` server:** Serves multi-tenant temporal memory read/write tools to `Claude Desktop`, `Cursor`, and `MCP` clients.
* **Multi-tenant namespaces:** Isolates group and project memories inside shared graph deployments.
* **Active `Zep CE` replacement:** Superseded deprecated `getzep/zep` CE (April 2025) under `Apache-2.0`.
* **Pluggable model clients:** Supports `OpenAI`, `Anthropic`, `Gemini`, `Azure`, and local OpenAI-compatible servers.
* **Async `graphiti-core` SDK:** Packages Python APIs decoupled from commercial Zep Cloud / Konig SaaS.

```mermaid
flowchart LR
    Agent["Sharbh srx-mcp (Opt-In Interop)"] --> MCP["Graphiti MCP Server (Python v1.0.1)"]
    MCP --> Core["graphiti-core (Bi-Temporal Extraction)"]
    Core --> Hybrid["Hybrid Retrieval (Vector + FTS + Graph)"]
    Core --> DB["FalkorDB / Neo4j / Amazon Neptune"]
    Old["Deprecated getzep/zep CE"] -. "Replaced Apr 2025" .-> Core
```

---

## Release Notes and Feature Evolution

* **`Zep` paper and CE transition (April 2025):** Documented bi-temporal memory ([arXiv:2501.13956](https://arxiv.org/abs/2501.13956)) and moved open-source work from deprecated `zep` CE to `graphiti`.
* **`v1.0.1` (`33,689` stars, pushed `2026-12-19`):** Active `Apache-2.0` release with `FalkorDB`, `Neo4j`, `Neptune`, and reference `MCP` server.
* **Sharbh intake status (verified `2026-12-20`):** Opt-in external `MCP` **`Interop`** behind `TrustRank` bounds; local memory uses `srx-index.db`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `NEO4J_URI` / `USER` / `PASSWORD` | Env var | Connects external `Neo4j` DB | External team service only |
| `FalkorDB` / `Neptune` URL | Env var | Selects alternate graph store | Never bundled in `srxd` |
| `OPENAI_API_KEY` / base URL | Env var | Drives episode LLM extraction | Isolated off `srx-index` |
| Tenant / group ID | MCP arg | Scopes multi-tenant reads | Tagged low `TrustRank` |
| `valid_from` / `invalid_at` | Concept | Bi-temporal validity columns | Native in `srx-index.db` |

---

## Developer Workflow Analysis

1. **Deploy team graph externally:** Platform team runs `Graphiti` `MCP` + `FalkorDB` or `Neo4j` in Docker Compose.
2. **Attach via `srx-mcp`:** Sharbh connects externally and stamps retrieved edges low `TrustRank`.
3. **Keep code memory local:** `srx-index.db` stores bi-temporal `valid_from`, `invalid_at`, and `ChangeId` rows in `SQLite`.
4. **Skip LLM extraction for code:** Deterministic `tree-sitter` and `SCIP` updates track branch edits at zero token cost.
5. **Isolate poisoned PR text:** Untrusted issue/PR edges never trigger privileged tool calls without user approval.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v1.0.1` holds `33,689` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** Zep publishes external `LongMemEval`/`DMR` metrics, while Sharbh records no solo-laptop RSS gain over `SQLite` (`Unmeasured` local Docker + `FalkorDB`/`Neo4j` RAM vs. `<50 MB` `srxd`).
* **Hybrid retrieval count:** Merges `3` signals (`vector`, `full-text`, `graph traversal`) with zero extra LLM rerank call.

---

## Security Posture, CVEs, and User Pain Points

* **External graph DB + Python cost:** Running `Neo4j`, `FalkorDB`, or `Neptune` plus Python adds heavy RAM, Docker, and ops burden.
* **High ingestion LLM cost:** Entity, edge, and contradiction checks call an LLM on every ingested episode.
* **Eventual extraction delay:** Async ingestion lags before new repo decisions appear in queries.
* **Indirect memory poisoning:** Edges built from untrusted PRs/issues need low `TrustRank` labels before entering prompts.
* **No native Git `ChangeId` link:** Tracks episode timestamps rather than atomic worktrees or `HolisticCheckpoint` snapshots.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.0.1` as of `2026-12-20`; memory poisoning and graph DB auth dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Large adoption (`33,689` stars, `v1.0.1`, `Apache-2.0`); clean bi-temporal invalidation; zero-LLM-rerank `3`-signal hybrid retrieval; `MCP` server. |
| **Weaknesses** | External graph DB + Python stack; high per-episode LLM cost; async ingest lag; no `ChangeId` binding. |
| **Opportunities** | Reuse bi-temporal validity columns (`valid_from`, `invalid_at`) natively in `SQLite` `srx-index.db` (`FF-MEM-001`). |
| **Threats** | Indirect prompt injection via shared graph edges and runaway LLM bills on rapid repo churn. |

### Strategic Takeaways

* **SO:** Attach existing `Neo4j`/`FalkorDB` + Graphiti deployments via `rmcp`/`srx-mcp` with `TrustRank` tagging (`FF-MEM-001`).
* **WO:** Implement bi-temporal `valid_from`, `invalid_at`, and `ChangeId` columns straight inside `SQLite` `srx-index.db` (`ADR-0001`, `ADR-0002`).
* **ST:** Keep deterministic `tree-sitter`/`SCIP` code indexing free of LLM extraction costs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Neo4j`, `FalkorDB`, or Python memory daemons inside single-user Sharbh installs (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Graphiti` (`Apache-2.0` `Interop`) | `Cognee` (`Apache-2.0`) | `Sharbh srx-index` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + DB/LLM) | `Apache-2.0` (`$0` + LLM) | `MIT` core (`$0`, zero tokens) | Zero token tax |
| **Idle Footprint** | Python + `Neo4j`/`FalkorDB` | Python + `3` stores | Embedded `SQLite` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Heavy local DB Compose | Heavy multi-store | Full `AirgapLocal` default | Local-first |
| **Bi-Temporal Model** | Valid + ingestion time | `ECL` ontology graph | `valid_from`/`invalid_at`/`ChangeId` | Atomic history |
| **Sharbh Status** | Optional `MCP` `Interop` | Separate `Interop` | Built-in local index | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Team Knowledge Eng** | Track evolving facts over time. | Stale edges contradict decisions. | Zero; keep Graphiti `MCP` external. | Low-`TrustRank` `srx-mcp`. |
| **Solo Developer** | Keep fast branch-accurate recall. | `Neo4j` + LLM cost kills speed. | Zero; built-in `SQLite` index. | Zero-LLM `srx-index.db`. |
| **Security Engineer** | Stop poisoned PR memory edges. | Shared graphs mix trust tiers. | Low; enforce `TrustRank` rules. | Privilege-gated recall. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `MCP` server returns fake facts. | Pinned `srx-mcp` server config. | Authenticate `MCP` endpoint. |
| **Tampering** | Poisoned PR writes misleading edge. | Non-destructive interval history. | Label external edges low `TrustRank`. |
| **Repudiation** | Disputed stale decision in code. | Ingestion timestamp tracking. | Bind local edits to `ChangeId`. |
| **Information Disclosure** | Cross-tenant read leaks team notes. | Group/tenant ID scoping. | Audit namespace ACLs pre-query. |
| **Denial of Service** | Episode storm burns LLM quota. | Async queue handling. | Never auto-ingest raw code diffs. |
| **Elevation of Privilege** | Retrieved edge invokes shell tool. | None inside pure memory SDK. | Enforce `Cedar` + `TrustRank` gate. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Indirect injection via memory edge** | Critical | Medium | Unsafe tool invocation | `TrustRank` + `Cedar` | Require user confirm on tainted plan. |
| **Unbounded ingestion LLM bill** | High | High | API budget spike | Cost alert | Keep code symbols on `tree-sitter`. |
| **Stale edge after fast branch flip** | High | High | Wrong API/symbol edit | `ChangeId` mismatch | Read live code from `srx-index.db`. |
| **Graph DB auth misconfig** | High | Medium | Exposed team memory | Startup audit | Keep DB off public interfaces. |
| **Docker Compose outage locally** | Low | Medium | Team memory unreachable | `MCP` health check | Degrade cleanly to local `SQLite`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and AI engineers who build shared multi-tenant agent memory across teams; solo developers hit heavy `Neo4j` or `FalkorDB` setup friction. |
| **Positioning & Messaging** | Zep positions `Graphiti` (`v1.0.1`) as the active `Apache-2.0` successor to deprecated `getzep/zep` CE for real-time bi-temporal knowledge graphs. |
| **Distribution & Acquisition Channels** | Open-source GitHub funnel (`33,724` stars), Python `graphiti-core` package, Docker Compose recipes, and built-in `MCP` server integrations for `Claude Desktop` and `Cursor`. |
| **Pricing, Packaging & Monetization** | Core framework is free `Apache-2.0` (`$0`) plus user-paid `Neo4j`/`FalkorDB`/`Neptune` and LLM extraction tokens. Commercial Zep Cloud / Konig SaaS pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via `MCP` and Docker Compose pulls teams toward managed Zep Cloud / Konig SaaS once self-hosted graph ops grow complex. |
| **Ecosystem, Partnerships & Moats** | Three graph backends (`FalkorDB`, `Neo4j`, `Amazon Neptune`), multi-provider LLM clients, and the cited Zep paper (`arXiv:2501.13956`) build temporal memory mindshare. |
| **Retention, Expansion & Risks** | Multi-tenant namespaces increase team stickiness. Per-episode LLM extraction bills, async ingest lag, and untrusted PR edge poison threaten retention. |

### Sharbh Counter-GTM Playbook

* **Optional `MCP` bridge compatibility:** Position `Graphiti` strictly as an opt-in external team memory `Interop` server behind `rmcp` and `srx-mcp`, with `TrustRank` labels on retrieved edges (`FF-MEM-001`).
* **Zero-lock-in local-first expansion:** Let solo developers start with embedded `MIT` `SQLite` `srx-index.db` (`valid_from`, `invalid_at`, `ChangeId`) and deterministic `tree-sitter`/`SCIP` updates at zero LLM cost (`ADR-0001`–`ADR-0008`).
* **Strict boundary messaging:** Keep `Neo4j`, `FalkorDB`, `Amazon Neptune`, and Python memory daemons outside `srxd`. Single-user Sharbh stays under `<50 MB` idle RSS and `AirgapLocal` ready.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong `Apache-2.0` bi-temporal invalidation model solving contradictory stale facts across multi-session agents.
* Zero-LLM-rerank hybrid retrieval combining vector, full-text, and graph traversal cleanly.

### How Sharbh Outperforms or Uses It

* **Opt-in external `MCP` `Interop`:** Teams running `Neo4j`/`FalkorDB` + Graphiti attach it externally via `rmcp` / `srx-mcp` with `TrustRank` labels on returned edges (`ADR-0001`, `ADR-0005`, `FF-MEM-001`).
* **Zero-daemon `SQLite` default:** Solo Sharbh installs run bi-temporal validity columns (`valid_from`, `invalid_at`, `ChangeId`) directly inside `srx-index.db` with zero Python or external graph DB (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **No LLM cost for code facts:** Deterministic `tree-sitter` / `SCIP` symbol updates never burn extraction tokens (`ADR-0004`, `ADR-0006`, `ADR-0007`).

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
