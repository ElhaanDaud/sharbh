# Graphiti (`getzep/graphiti`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [getzep/graphiti](https://github.com/getzep/graphiti)
* **Access & License:** Open-source, **Apache-2.0** *(active replacement for deprecated `getzep/zep` CE)*
* **Language / Stack:** **Python** (`graphiti-core`) + external graph database (Neo4j, FalkorDB, or Neptune)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Graphiti** (`getzep/graphiti`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getzep/graphiti` | SPDX `Apache-2.0` | release `v1.0.1` | stars `33,689` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Graphiti constructs **bi-temporal knowledge graphs** that track when entities and facts became valid and when they were superseded—invalidating stale facts without deleting historical audit state.

---

## Architectural Trade-offs & Limitations

* **External graph DB + Python service:** Too heavy for default single-laptop local-first installation (`<50 MB` idle `srxd`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Strong Apache-2.0 temporal invalidation model solving stale-fact contradictions in long-running agent memory.

### How Sharbh Outperforms or Uses It
* **Opt-in external MCP server only (`Interop`):** Teams running Neo4j/FalkorDB + Graphiti attach it externally via `rmcp` / `srx-mcp` with `TrustRank` labeling on retrieved edges.
* Local default remains zero-service SQLite storage with explicit validity timestamps and `ChangeId` links inside `srx-index.db`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Neo4j/FalkorDB or a Python memory server for local developer workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
