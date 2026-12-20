# dbt OSS v2.0 + dbt-mcp

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dbt-labs/dbt](https://github.com/dbt-labs/dbt)
* **Access & License:** `dbt OSS` v2.0 **Apache-2.0** *(mid-2026 merge of former ELv2 `dbt-fusion` back into `dbt-core`)*; default proprietary `dbt` Fusion distribution governed by **dbt Product Licensing Agreement** *(excluded)*; `dbt-labs/dbt-mcp` verified **`Apache-2.0`** *(note: verify exact bundled distribution/feature delta per release)*
* **Language / Stack:** **Rust** (v2.0 / `dbt OSS` engine; legacy v1.x was Python) + `dbt-mcp` MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dbt OSS v2.0 + `dbt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/dbt` | SPDX `Apache-2.0` | release `v2.0.15` | stars `14,317` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

dbt models SQL analytics transformations as a DAG with deterministic compilation, lineage graphs, schema tests, and semantic-layer definitions.

* **2025–2026 licensing shift and dual distribution:**
  * In May 2025, `dbt-fusion` (Rust engine) launched partially under **ELv2** while Python `dbt-core` v1.x remained `Apache-2.0`.
  * In mid-2026, `dbt-fusion` was archived and merged into `dbt-core` for **v2.0**, relicensing the core Rust runtime as **`Apache-2.0`** under the distribution name **`dbt OSS`**.
  * The default standard `dbt` distribution (full Fusion binary plus commercial platform extras) remains under the proprietary **dbt Product Licensing Agreement**, and the exact feature delta excluded from `dbt OSS` requires per-release verification.
* **`dbt-mcp` (`Apache-2.0`):** Official MCP server (`dbt-labs/dbt-mcp`) exposing project metadata, model logic, lineage graphs, and semantic-layer definitions to coding agents across dbt Core, v2/Fusion, and dbt Platform.

---

## Architectural Trade-offs & Limitations

* **Packaging footgun:** Installing the default `dbt` binary pulls the proprietary dbt Product Licensing Agreement build rather than the `Apache-2.0` `dbt OSS` v2.0 build.
* **Warehouse-centric model:** Targets external analytical warehouses (Snowflake, BigQuery, Databricks, Postgres) without native transactional DB-per-worktree branching.
* **Opaque external DAG:** dbt owns its own compilation, macro expansion, and adapter state rather than integrating directly into Sharbh's Rust workspace crates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Industry-standard SQL DAG compilation, column/model lineage graphs, and test contracts for analytics engineering repositories.
* Both `dbt OSS` v2.0 and `dbt-labs/dbt-mcp` carry `Apache-2.0` licensing, avoiding ELv2 copyleft/source-available conflicts when pinned explicitly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked strictly as an opaque leaf DAG node via CLI (explicitly pinning `dbt OSS` v2.0 `Apache-2.0`, never the proprietary standard Fusion installer) plus optional `dbt-mcp` (`Apache-2.0`) behind `AgentPolicyGate`, `Cedar` authorization, and the host egress proxy.
* **Zero Cargo coupling:** Even though `dbt OSS` v2.0 is written in Rust, Sharbh keeps it out-of-process so warehouse adapters, proprietary binary extras, and release cadence churn cannot leak into `srxd`.
* **Local analytical inspection:** For local trace/Parquet analysis without a warehouse, Sharbh uses in-process `duckdb` inside `srx-index`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles or auto-installs the proprietary default `dbt` Fusion distribution under the dbt Product Licensing Agreement.
* Never binds core workspace DAG orchestration to warehouse-only SQL tooling; dbt remains a leaf target in Sharbh's task DAG.
* Keeps software engineering workflows fully functional offline when no analytics warehouse or dbt binary is installed.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
