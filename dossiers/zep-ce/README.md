# `getzep/zep` Community Edition (CE)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [getzep/zep](https://github.com/getzep/zep)
* **Access & License:** Open-source **`Apache-2.0`** (**deprecated and unmaintained** upstream since April 2025; Zep Cloud, Konig, and BYOC/BYOK tiers are **Proprietary**)
* **Language / Stack:** **Go** legacy memory server (superseded by Python `getzep/graphiti` + proprietary cloud)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`getzep/zep` CE** (`getzep/zep`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getzep/zep` | SPDX `Apache-2.0` | release `zep-ingest-v0.4.1` | stars `5,052` | pushed `2026-12-04` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Zep Community Edition (CE) shipped a self-hosted Go memory server for conversational threads, entity extraction, and vector summaries before Zep discontinued maintenance in April 2025 in favor of **Graphiti** and proprietary **Zep Cloud**.

* **Legacy Go REST server:** Stored chat histories, message windows, and derived summaries behind HTTP endpoints backed by Postgres/pgvector.
* **Asynchronous NLP extraction:** Generated summaries, named entities, and memory tokens in background workers after message ingestion.
* **Community Edition deprecation:** Zep ended active CE server maintenance in **April 2025**, citing conflict between self-hosted simplicity and multi-tenant cloud architecture.
* **Graphiti open-source split:** Redirected open-source engineering to **`getzep/graphiti`** (`Apache-2.0`), a bi-temporal knowledge graph library tracking fact validity intervals.
* **Pluggable Graphiti backends:** Supports Neo4j, FalkorDB, and Amazon Neptune instead of CE's legacy Postgres memory server schema.
* **Proprietary Zep Cloud layer:** Moves managed Context Lake ingestion, the Konig graph database service, observation layers, and governance controls behind closed SaaS.
* **Enterprise BYOC & BYOK:** Offers private VPC deployment (`BYOC`) and customer-managed encryption keys (`BYOK`) strictly under commercial enterprise contracts.
* **Bi-temporal fact invalidation:** Tracks both event occurrence time and ingestion time in Graphiti so updated facts supersede stale edges without destructive deletes.
* **Ingest utility remnants:** Recent repo activity centers on narrow companion packages such as `zep-ingest-v0.4.1` rather than revitalizing the deprecated CE daemon.
* **Session & user memory scopes:** Modeled per-user and per-session namespaces to retrieve short-term sliding windows beside long-term facts.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Deprecated / minimal | Legacy server binary and narrow ingest utilities (`zep-ingest`). |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor plugin or LSP integration. |
| Web | Deprecated (CE) / SaaS | Legacy CE admin UI unmaintained; active console lives in proprietary Zep Cloud. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Legacy CE env vars:** `ZEP_AUTH_SECRET`, `ZEP_STORE_POSTGRES_DSN`, and `ZEP_OPENAI_API_KEY` configured older Docker self-hosted stacks.
* **Cloud SDK migration:** Active Python/TS SDKs require `ZEP_API_KEY` pointing at managed Zep Cloud rather than local CE containers.
* **Graphiti MCP wrapper:** Community and official integrations now wrap `getzep/graphiti` as an MCP server instead of targeting `getzep/zep` CE.

---

## Architecture

```mermaid
flowchart LR
    Agent["Legacy Agent Client"] --> CE["Deprecated getzep/zep Go CE (Frozen)"]
    CE --> PG["Postgres + pgvector"]
    Split["April 2025 Product Split"] --> Graphiti["Active Apache-2.0 getzep/graphiti"]
    Split --> Cloud["Proprietary Zep Cloud / BYOC / Konig"]
    Graphiti --> GraphDB["Neo4j / FalkorDB / Neptune"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** No maintained runtime RSS or latency benchmarks exist for deprecated `getzep/zep` CE (`unmeasured` current self-hosted performance).
* **Repository baseline:** `5,052` GitHub stars, latest release tag `zep-ingest-v0.4.1`, pushed `2026-12-04`.
* **Maintenance inflection:** Full CE server maintenance officially stopped in April 2025; new features ship exclusively in Graphiti or Zep Cloud.

---

## Architectural Trade-offs, Security & User Pain Points

* **Abandoned self-hosted server:** Running deprecated CE leaves operators exposed to unpatched Go dependencies, stale LLM model adapters, and broken SDK compatibility.
* **Bait-and-switch migration friction:** Teams that adopted CE for self-hosted data sovereignty face forced migration to proprietary Zep Cloud, paid BYOC contracts, or assembling Graphiti plus a graph database manually.
* **Heavy external graph requirements:** Graphiti requires operating Neo4j, FalkorDB, or Neptune plus LLM extraction calls on every episode ingest.
* **High extraction token cost:** Background entity extraction and bi-temporal edge maintenance multiply token usage on fast-moving coding sessions.
* **Version/release confusion:** Continued utility releases (`zep-ingest-*`) inside the legacy repo mislead evaluators into thinking CE server remains supported.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historical pioneer in conversational memory APIs and the precursor to Graphiti's bi-temporal fact-invalidation model.
* Demonstrated the value of separating short-term session windows from long-term structured entities.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, embeds, or targets deprecated `getzep/zep` CE inside its `MIT` workspace.
* **Zero-daemon SQLite memory:** Sharbh stores verified codebase facts, provenance links, and temporal validity intervals locally inside `srx-kernel.db` with `TrustRank` decay bounds and zero external graph DB.
* **Optional Graphiti MCP bridge:** Teams wanting an external temporal knowledge graph connect active `getzep/graphiti` (`Apache-2.0`) out-of-process over MCP (`Interop`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on deprecated Community Edition servers whose core roadmap moved behind proprietary cloud tiers.
* Requiring Dockerized Postgres or Neo4j clusters for single-developer local coding memory.

---

## Primary Sources

* [getzep/zep GitHub repository (legacy CE)](https://github.com/getzep/zep)
* [getzep/graphiti GitHub repository (active Apache-2.0 successor)](https://github.com/getzep/graphiti)
* [Zep official CE deprecation announcement](https://blog.getzep.com)
* [Zep enterprise Cloud and BYOC overview](https://www.getzep.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Mem0 Dossier](../mem0/README.md)
* [Design Directory Index](../README.md)
