# WrenAI

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [Canner/WrenAI](https://github.com/Canner/WrenAI)
* **Access & License:** Path-based multi-licensing: `core/**`, `sdk/**`, `skills/**`, `examples/**`, and root files **`Apache-2.0`**; `docs/**` `CC-BY-4.0`; repository root carries preemptive **`LICENSE-AGPL-3.0`** for potential future/enterprise modules
* **Language / Stack:** Rust (`wren-core` built on Apache DataFusion) + Python (`wrenai` CLI/SDK, PyO3, FastAPI, Hamilton, LanceDB/ONNX memory) + TypeScript/Next.js (`wren-ui`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **WrenAI** (`Canner/WrenAI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canner/WrenAI` | SPDX `NOASSERTION` | release `wren-v0.19.0` | stars `18,589` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

WrenAI builds a semantic layer and Text-to-SQL engine over heterogeneous analytical and transactional data sources.

* **Modeling Definition Language (MDL):** Represents logical business semantics (models, relationships, calculated fields, cubes) in Git-friendly YAML/JSON decoupled from physical warehouse schemas.
* **Rust query translation (`wren-core`):** Uses Apache DataFusion (`Apache-2.0`) to translate semantic MDL intents into dialect-specific SQL across 22+ data sources, exposing a native MCP server for schema discovery and query validation.
* **Path-based multi-license boundary:** Per-package manifests govern licensing — `core/**`, `sdk/**`, `skills/**`, and `examples/**` are mapped to `Apache-2.0`, `docs/**` to `CC-BY-4.0`, and the repository root preemptively includes `LICENSE-AGPL-3.0` reserved for future or commercial modules.

---

## Architectural Trade-offs & Limitations

* **Heavy full-stack footprint:** Running the complete WrenAI stack combines Rust, Python (FastAPI, Hamilton, PyO3, LanceDB/ONNX), and TypeScript/Next.js (`wren-ui`), far exceeding a lightweight local ADE runtime.
* **AGPL-3.0 path-audit burden:** The presence of `LICENSE-AGPL-3.0` at the repo root requires strict path-by-path manifest auditing before referencing or reusing any subdirectory, creating ongoing license-drift risk on upstream updates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Git-friendly MDL YAML models cleanly separate logical business definitions from noisy physical table schemas for coding and data agents.
* `wren-core` demonstrates practical Apache DataFusion semantic SQL planning under `Apache-2.0`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Data-engineering teams already using WrenAI connect to its MCP server out-of-process behind `AgentPolicyGate`, `Cedar` authorization, and the host egress proxy.
* **Strict license quarantine:** Sharbh treats per-package manifests as authoritative and explicitly excludes any `AGPL-3.0` paths or `LICENSE-AGPL-3.0` modules from Cargo graphs and release artifacts. Any future clean-room evaluation of `wren-core` remains strictly scoped to verified `Apache-2.0` Rust crates.
* **Zero Python/Next.js tax locally:** Local analytical queries inside Sharbh run directly over `duckdb` inside `srx-index` without deploying FastAPI, Hamilton, LanceDB, or Next.js UI containers.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles the full Rust + Python + Next.js + LanceDB WrenAI stack inside Sharbh.
* Never ingests repository trees containing `LICENSE-AGPL-3.0` without automated per-path license enforcement.
* Keeps solo offline workflows operational without WrenAI present.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
