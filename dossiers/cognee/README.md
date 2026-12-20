# Cognee (`topoteretes/cognee`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [topoteretes/cognee](https://github.com/topoteretes/cognee)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Python** modular **`ECL`** (`Extract -> Cognify -> Load`) hybrid graph + vector + relational memory SDK and **MCP server**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cognee** (`topoteretes/cognee`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `topoteretes/cognee` | SPDX `Apache-2.0` | release `v1.6.17` | stars `34,099` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Cognee (`topoteretes/cognee`) is an `Apache-2.0` modular AI memory platform transforming unstructured documents, code, and agent traces into linked **knowledge graphs + vector embeddings** via its **`ECL` (`Extract`, `Cognify`, `Load`)** pipeline.

* **Modular `ECL` pipeline:** Splits memory ingestion into `Extract` (parse heterogeneous docs/code), `Cognify` (LLM entity/ontology graph extraction), and `Load` (hybrid persistence).
* **`cognify` operation:** Uses LLMs to extract structured entities, semantic relationships, and ontology links from raw ingested chunks.
* **`memify` consolidation:** Runs memory pruning, reinforcement, and synchronization passes so agents retrieve coherent active chunks over time.
* **Triple hybrid storage:** Combines knowledge graphs (relationship traversal), vector embeddings (semantic similarity), and relational stores for cross-referenced recall.
* **Pluggable database adapters:** Supports swapping graph, vector, and relational backends depending on local dev versus enterprise deployment targets.
* **Built-in MCP server (`v1.6.x`):** Exposes dataset discovery, write, and query endpoints over MCP so tools like `Claude Code` connect natively.
* **`v1.6` dataset & ownership controls:** Refined MCP sign-in flows, multi-dataset discovery, and per-dataset ownership boundaries.
* **Ontology grounding:** Constrains entity extraction against custom domain ontologies to reduce hallucinated edge labels.
* **Python SDK ergonomics:** Provides async Python functions (`cognee.add`, `cognee.cognify`, `cognee.search`, `cognee.memify`) for custom pipelines.
* **Organization-wide knowledge sharing:** Targets teams pooling prose docs, tickets, architecture notes, and code into one shared memory backend.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Partial / SDK | Python SDK (`add`, `cognify`, `memify`, `search`) plus MCP server launcher. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP target | Connects to coding IDEs and agents via the built-in MCP server. |
| Web | Optional UI / cloud | Separate dashboard/cloud options outside local core library. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core pipeline API:** `cognee.add()`, `cognee.cognify()`, `cognee.memify()`, and `cognee.search()` backed by configurable vector/graph/relational DSNs.
* **LLM & embedding config:** Reads `LLM_API_KEY`, `LLM_PROVIDER`, `LLM_MODEL`, and embedding-provider env vars for extraction runs.
* **MCP server:** Exposes dataset discovery and semantic/graph search tools over stdio/HTTP MCP transports (`v1.6.17`).

---

## Architecture

```mermaid
flowchart LR
    Src["Docs / Tickets / Code / Traces"] --> Ext["Extract Stage"]
    Ext --> Cog["Cognify Stage (LLM Ontology Extraction)"]
    Cog --> Mem["Memify Stage (Consolidation / Pruning)"]
    Mem --> Store["Hybrid Store: Graph + Vector + Relational"]
    Store --> MCP["Cognee MCP Server (v1.6.17)"]
    MCP --> Agent["Sharbh srx-mcp (Low TrustRank Interop)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v1.6.17` holds `34,099` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** Upstream publishes no solo-laptop idle-RSS or per-commit incremental indexing latency benchmarks against SQLite FTS5 (`unmeasured` ingestion token cost per repository MB).
* **Multi-store baseline:** Requires coordinating `3` logical storage roles (graph + vector + relational) plus LLM calls during `cognify`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Python + multi-store footprint:** Python dependencies plus graph/vector backends exceed Sharbh's `<50 MB` idle single-binary target.
* **High `cognify` LLM token cost:** Calling an LLM to extract entities/edges on rapidly changing source files burns far more tokens than deterministic `tree-sitter` / `SCIP` indexing.
* **Cold-start latency:** Booting Python memory SDKs and external graph/vector connections adds noticeable startup overhead.
* **Stale-code drift risk:** Derived entity graphs lag behind rapid local branch switches or uncommitted CoW worktree edits unless tightly invalidated.
* **Indirect prompt-injection surface:** External tickets/docs indexed into shared graphs must stay tagged low `TrustRank` so poisoned snippets cannot drive privileged tool calls.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Flexible `Apache-2.0` `ECL` (`cognify` / `memify`) framework with MCP integration for organizations unifying prose docs, tickets, and code externally.

### How Sharbh Outperforms or Uses It

* **Opt-in external MCP `Interop`:** Teams running Cognee attach it via `srx-mcp` strictly behind low-`TrustRank` bounds—zero Python or graph DBs bundled inside Sharbh's `MIT` core.
* **Deterministic zero-LLM local index:** `srx-index` indexes live workspaces with `tree-sitter`, `SCIP`/`LSP`, SQLite FTS5, and `sqlite-vec`—zero extraction token cost and instant branch freshness.
* **Single-daemon simplicity:** Keeps solo laptops completely free of external vector/graph services.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling Python `ECL` pipelines or multi-store graph databases into a local-first Rust ADE.
* Paying LLM extraction tokens to index code symbols that `tree-sitter` and `SCIP` extract deterministically.

---

## Primary Sources

* [topoteretes/cognee GitHub repository](https://github.com/topoteretes/cognee)
* [Cognee official documentation](https://docs.cognee.ai)
* [Cognee v1.6.17 releases](https://github.com/topoteretes/cognee/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Graphiti Dossier](../graphiti/README.md)
* [Mem0 Dossier](../mem0/README.md)
* [Design Directory Index](../README.md)
