# Cognee (`topoteretes/cognee`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [topoteretes/cognee](https://github.com/topoteretes/cognee)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (modular ECL: Extract, Cognify, Load pipeline over vector + graph stores)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cognee** (`topoteretes/cognee`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `topoteretes/cognee` | SPDX `Apache-2.0` | release `v1.6.17` | stars `34,099` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Cognee runs a modular **ECL (Extract -> Cognify -> Load)** pipeline combining vector embeddings with knowledge-graph construction across heterogeneous documents and source repositories.

---

## Architectural Trade-offs & Limitations

* **Heavy Python & multi-store stack:** Increases local maintenance, memory footprint, and cold-start overhead beyond a single-binary Rust ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Flexible Apache-2.0 ingestion pipeline for organizations combining prose docs, tickets, and code into a shared external knowledge store.

### How Sharbh Outperforms or Uses It
* **Opt-in external MCP server only (`Interop`):** Attaches via `srx-mcp` with low `TrustRank` bounds; local indexing runs natively inside `srx-index` (Tree-sitter + SCIP/LSP + SQLite FTS5 / `sqlite-vec`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Python ECL pipelines or external graph DBs into Sharbh's local-first core.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
