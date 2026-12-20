# Vanna

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [vanna-ai/vanna](https://github.com/vanna-ai/vanna)
* **Access & License:** **MIT** *(`vanna-ai/vanna` **archived read-only on March 29, 2026**; active development shifted to commercial Vanna Cloud)*
* **Language / Stack:** Python (Vanna 2.0 agent framework, vector tool memory, row-level security hooks, SSE frontend components)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Vanna** (`vanna-ai/vanna`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vanna-ai/vanna` | SPDX `MIT` | release `v2.0.2` | stars `23,771` | pushed `2026-02-02` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Vanna implemented RAG-based Text-to-SQL by indexing DDL, documentation, and verified SQL pairs inside a vector store. Vanna 2.0 added user-aware permission hooks, row-level security wrappers, and SSE streaming components before the open-source repository was archived read-only on March 29, 2026.

---

## Architectural Trade-offs & Limitations

* **Archived / unmaintained:** Read-only since March 29, 2026 with active engineering moved to commercial Vanna Cloud SaaS, leaving security fixes and dependency maintenance stalled.
* **Python runtime & no schema tooling:** Requires Python/vector-store plumbing and provides no deterministic schema diffing, migration generation, or DB-per-worktree branching.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically demonstrated practical retrieval grounding of DDL plus verified SQL exemplars alongside per-user row-level security hooks.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default workflows because the upstream OSS repository is archived read-only and active development moved to proprietary SaaS.
* **Active local-first alternatives:** Sharbh uses native `duckdb` inside `srx-index` for local analytical SQL, Rust AST + engine-level `READ ONLY` transaction guards for safe agent queries, and optional maintained `Interop` tools (`DBHub`, `Dolt`/`DoltgreSQL`, `dbt OSS` v2.0, or license-audited `WrenAI`) when semantic layers or external warehouses are needed.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never adopts archived, unmaintained Python repositories whose active successor is closed commercial SaaS.
* Never relies on vector-retrieved SQL strings alone without AST validation and engine-enforced read-only transaction backstops.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
