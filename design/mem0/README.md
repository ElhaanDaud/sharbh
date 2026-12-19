# Mem0 (`mem0ai/mem0`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source core **Apache-2.0**; managed cloud platform **Proprietary**
* **Language / Stack:** **Python / TypeScript**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mem0** (`mem0ai/mem0`)

---

## Core Concepts & Technical Mechanisms

Mem0 distills conversational turns into structured vector/graph memory facts with automatic deduplication and conflict resolution across pluggable storage backends.

---

## Architectural Trade-offs & Limitations

* **Extra LLM extraction calls per turn:** Raises latency and token spend inside tight local coding loops.
* **Python/TS dependency & un-trusted memory poisoning:** Lacks `TrustRank × ActionRisk` non-amplification bounds and duplicates local SQLite memory storage.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical Apache-2.0 fact-extraction and conflict-resolution API for teams already running a shared Mem0 MCP server.

### How Sharbh Outperforms or Uses It
* **Opt-in external MCP server only (`Interop`):** Exposed behind `ade-mcp-port` with low `TrustRank` tainting on returned facts; never bundled into Sharbh's core.
* Sharbh's native memory stores live locally in Rust over SQLite (`Core`/`Recall`/`Archival` + `TrustRank` lattice).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never adds per-turn cloud LLM extraction calls on the critical path of local code edits.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
