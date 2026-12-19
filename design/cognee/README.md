# Cognee (`topoteretes/cognee`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (modular ECL: Extract, Cognify, Load pipeline over vector + graph stores)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cognee** (`topoteretes/cognee`)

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
* **Opt-in external MCP server only (`Interop`):** Attaches via `ade-mcp-port` with low `TrustRank` bounds; local indexing runs natively inside `ade-index-worker` (Tree-sitter + SCIP/LSP + SQLite FTS5 / `sqlite-vec`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Python ECL pipelines or external graph DBs into Sharbh's local-first core.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
