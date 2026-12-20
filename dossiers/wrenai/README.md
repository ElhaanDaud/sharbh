# WrenAI

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [Canner/WrenAI](https://github.com/Canner/WrenAI)
* **Access & License:** Path-based multi-licensing: `core/**`, `sdk/**`, `skills/**`, `examples/**`, and root files **`Apache-2.0`**; `docs/**` **`CC-BY-4.0`**; repository root preemptively ships **`LICENSE-AGPL-3.0`** reserved for potential future or specialized modules
* **Language / Stack:** Rust (`wren-core` built on Apache DataFusion) + Python (`wrenai` CLI/SDK, PyO3, FastAPI, Hamilton, LanceDB/ONNX memory) + TypeScript/Next.js (`wren-ui`) + `mcp-server`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **WrenAI** (`Canner/WrenAI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canner/WrenAI` | SPDX `NOASSERTION` | release `wren-v0.19.0` | stars `18,589` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

WrenAI (`wren-v0.19.0`, merging the formerly separate `wren-engine`) provides a semantic layer, Text-to-SQL engine, and `MCP` context server over analytical and transactional warehouses.

* **Modeling Definition Language (`MDL`):** Captures logical business semantics — models, joins/relationships, calculated fields, metrics, and dimensions — in Git-friendly YAML/JSON decoupled from physical table schemas.
* **Rust semantic engine (`wren-core`):** Built on **Apache DataFusion** (`Apache-2.0`) to analyze `MDL`, optimize plans, and translate intents into dialect-specific SQL across 22+ databases.
* **Native `MCP` server (`mcp-server`):** Lets coding and data agents (`Claude Code`, `Cursor`, `MCP` clients) discover semantic models, validate SQL, and execute safe queries.
* **Python orchestration stack:** Wraps `wren-core` via `PyO3` alongside FastAPI, Hamilton pipelines, and LanceDB/ONNX memory indexing for retrieval-augmented SQL generation.
* **Next.js GenBI UI (`wren-ui`):** Offers a browser-based workspace for modeling `MDL`, exploring generated charts, and curating business context.
* **Path-based license split:** Maps `core/**`, `sdk/**`, `skills/**`, and `examples/**` to `Apache-2.0`, `docs/**` to `CC-BY-4.0`, and reserves `LICENSE-AGPL-3.0` at repo root for future copyleft modules.
* **Agent-friendly abstraction:** Shields LLMs from cryptic warehouse column names and fragile ad-hoc joins by grounding prompts in version-controlled `MDL` definitions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `wrenai` Python CLI/SDK for MDL authoring, validation, and engine execution. |
| TUI | None | No full-screen TUI workspace; browser UI serves interactive workflows. |
| Desktop GUI | None | No native desktop GUI; runs locally via containers and web UI. |
| IDE | Partial | Integrates with coding agents via `mcp-server` (`Claude Code`, `Cursor`, compatible MCP clients). |
| Web | Full | `wren-ui` Next.js GenBI dashboard for semantic modeling, Q&A, and chart views. |
| Mobile | None | No mobile client. |
| Tablet | Partial | Browser web UI accessible on tablets outside desktop-first workflows. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Consolidated monorepo:** Absorbed the formerly standalone `wren-engine` codebase into `Canner/WrenAI` under `core/**`.
* **License audit rule:** Per-path `LICENSE` manifests override GitHub's `NOASSERTION` SPDX summary; check every subtree individually before reusing any artifact.
* **Warehouse connectors:** Connects via DataFusion dialects across 22+ SQL sources (`Postgres`, `DuckDB`, `Snowflake`, `BigQuery`, `ClickHouse`, `MySQL`, others).
* **Local `MCP` bridge:** Exposes `MDL` schema lookup and SQL dry-run validation tools through `mcp-server`.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent / Data Workflow"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> MCP["External WrenAI mcp-server (Out-of-Process)"]
  MCP --> Core["wren-core (Rust / Apache DataFusion / MDL)"]
  Core --> DB["External Warehouses (22+ SQL Dialects)"]
  Local["Local Analytics"] --> Duck["srx-index + duckdb (No Python / Next.js)"]
```

* Out-of-process `MCP` attachment quarantines `LICENSE-AGPL-3.0` repo paths and skips FastAPI/Hamilton/Next.js overhead for local analytical tasks.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `18,589` GitHub stars, release `wren-v0.19.0`, pushed `2026-12-18`, SPDX `NOASSERTION` (`Canner/WrenAI` multi-licensed tree).
* **Dialect breadth:** Targets 22+ database dialects via `wren-core` and Apache DataFusion.
* **Benchmark note:** Sharbh contains no measured Text-to-SQL accuracy or latency comparison between `WrenAI` `MDL` queries and direct `duckdb` schema introspection.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy full-stack deployment:** Running the full suite stacks Rust (`wren-core`), Python (`PyO3`, FastAPI, Hamilton, LanceDB/ONNX), and TypeScript/Next.js (`wren-ui`).
* **`AGPL-3.0` path-audit burden:** Root-level `LICENSE-AGPL-3.0` creates ongoing license-drift risk on upstream updates unless automated path checks enforce exclusions.
* **Read/write SQL blast radius:** Connecting `mcp-server` with privileged warehouse credentials lets hallucinated queries mutate production tables or leak PII without read-only guards.
* **Duplicate memory stores:** Bundled LanceDB/ONNX indexing fragments local vector/memory state outside Sharbh's unified `srx-index.db`.
* **Warehouse egress exposure:** Cloud-warehouse credentials must remain strictly inside the host egress proxy rather than entering agent subprocess environments.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Git-friendly `MDL` YAML models cleanly separate logical business definitions from noisy physical schemas for AI agents.
* `wren-core` demonstrates practical semantic SQL translation on top of permissive **Apache DataFusion** (`Apache-2.0`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Data teams running WrenAI attach its `mcp-server` externally behind `AgentPolicyGate`, `Cedar` read-only rules, and the host egress proxy.
* **Strict license quarantine:** Treats per-path manifests as authoritative and blocks any `AGPL-3.0` path from entering Cargo graphs or release artifacts.
* **Lightweight local analytics:** Runs local analytical queries straight through `duckdb` inside `srx-index` with zero FastAPI, Hamilton, LanceDB, or Next.js containers.

### Structural Weaknesses Sharbh Refuses to Inherit
* No bundled Rust + Python + Next.js + LanceDB full-stack deployment inside Sharbh.
* No ingestion of repositories containing `LICENSE-AGPL-3.0` without automated per-path license gating.
* No solo offline workflow dependent on WrenAI services.

---

## Primary Sources

* [Canner/WrenAI GitHub repository](https://github.com/Canner/WrenAI)
* [WrenAI license manifest overview](https://github.com/Canner/WrenAI/blob/main/LICENSE)
* [Apache DataFusion query engine](https://datafusion.apache.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
