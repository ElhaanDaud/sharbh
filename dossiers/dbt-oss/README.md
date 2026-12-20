# dbt OSS v2.0 + `dbt-mcp`

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dbt-labs/dbt](https://github.com/dbt-labs/dbt)
* **Access & License:** `dbt OSS` v2.0 **Apache-2.0** *(mid-2026 merge of former ELv2 `dbt-fusion` back into `dbt-core`)*; default standard `dbt` distribution governed by **proprietary dbt Product Licensing Agreement** *(excluded)*; `dbt-labs/dbt-mcp` **Apache-2.0**
* **Language / Stack:** Pure Rust (`v2.0` / `dbt OSS` compiler & execution engine; legacy `v1.x` was Python), `Parquet` local artifacts, `ADBC`/`Arrow` adapters, companion `dbt-mcp` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dbt OSS v2.0 + `dbt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/dbt` | SPDX `Apache-2.0` | release `v2.0.15` | stars `14,317` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`dbt OSS` (`v2.0.15`) is the `Apache-2.0` Rust rewrite of the industry-standard analytics transformation tool. Following its May 2025 `ELv2` Fusion launch and mid-2026 unification back into `dbt-core`, `v2.0` pairs high-speed Rust SQL compilation with `ADBC`/`Arrow` adapters, `Parquet` artifacts, and the official `Apache-2.0` `dbt-mcp` server.

* **Mid-2026 `v2.0` relicensing shift:** Archived standalone `ELv2` `dbt-fusion`, merged its Rust runtime into `dbt-core`, and relicensed the open core (`dbt OSS`) under `Apache-2.0`.
* **Dual-distribution split (not BSL):** Ships free-to-install `dbt OSS` (`Apache-2.0`) alongside the proprietary default `dbt` package (`dbt Product Licensing Agreement`, adding commercial platform tooling).
* **Fast Rust SQL compiler:** Replaces legacy Python `dbt-core v1.x` parsing with a Rust engine delivering sharp parse-time speedups and native cross-dialect SQL comprehension.
* **`Parquet` local artifacts:** Writes compact `Parquet` artifacts instead of bloated JSON-only manifests on large analytics DAGs.
* **`ADBC` / `Arrow` adapter layer:** Streams columnar warehouse data efficiently over Apache Arrow Database Connectivity (`ADBC`).
* **DAG compilation and lineage:** Resolves `ref()` / `source()` SQL dependencies into deterministic execution graphs with schema tests and contracts.
* **`dbt-mcp` (`Apache-2.0`):** Exposes project metadata, model logic, lineage graphs, and semantic-layer definitions to coding agents across `dbt Core`, `v2`, and `dbt Platform`.
* **Proprietary IDE and column lineage:** Deep official IDE integrations, live LSP tooling, and rich column-level lineage sit inside the proprietary `dbt` distribution.
* **Metered `dbt State` boundary:** Advanced state-aware orchestration and high-volume target tracking integrate with proprietary platform tiers.
* **Opaque external DAG:** Owns macro expansion, adapter connections, and warehouse state externally rather than linking inside Sharbh's workspace crates.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `dbt` / `dbt OSS` CLI (`run`, `test`, `compile`, `build`, `ls`, `docs`) plus `dbt-mcp` server. |
| TUI | None | Structured CLI status output; no interactive TUI. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | Official proprietary IDE/LSP extension ships outside `dbt OSS` (`Apache-2.0`); OSS uses standard editors + `dbt-mcp`. |
| Web | Partial | Static generated docs site locally; hosted collaborative platform is commercial `dbt Cloud`. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Installer license footgun:** Running default `pip install dbt` installs the proprietary `dbt Product Licensing Agreement` binary—verify explicit `dbt OSS` (`Apache-2.0`) packaging instead.
* **Per-release delta audit:** Confirm exact feature differences between `Apache-2.0` `dbt OSS` and the proprietary `dbt` build on each minor release bump.
* **Warehouse profiles:** Reads `~/.dbt/profiles.yml` for adapter DSNs; avoid storing plaintext cloud warehouse keys in repo-local files.
* **Local offline target:** Pairing `dbt OSS` with `DuckDB` runs full compilation and `dbt test` suites offline without cloud warehouse spend.

---

## Architecture

```mermaid
flowchart LR
  Models["SQL Models + Macros (ref / source)"] --> Engine["dbt OSS v2.0 (Rust, Apache-2.0)"]
  Engine --> Art["Parquet Artifacts + Lineage Graph"]
  Engine --> ADBC["ADBC / Arrow Adapters"]
  ADBC --> WH["DuckDB (Local) / Snowflake / BigQuery / Postgres"]
  MCP["dbt-mcp Server (Apache-2.0)"] --> Art
  MCP --> Agent["Coding Agent (Sharbh srx-mcp)"]
```

* Keeping `dbt OSS` out-of-process isolates warehouse adapter churn and proprietary distribution extras cleanly outside `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `14,317` GitHub stars, release `v2.0.15`, pushed `2026-12-19`, license `Apache-2.0` (`dbt-labs/dbt`).
* **Engine transition:** Moving core compilation from Python `v1.x` to Rust `v2.0` cuts parse times drastically on large multi-thousand-model projects; Sharbh has not run a local benchmark comparing `v2.0.15` vs `v1.x`.
* **Local eval pairing:** Tested alongside `dbt-labs/ade-bench` using local `DuckDB` backends.

---

## Architectural Trade-offs, Security & User Pain Points

* **Default binary license trap:** Standard install paths pull the proprietary `dbt Product Licensing Agreement` binary instead of `Apache-2.0` `dbt OSS`.
* **Warehouse-centric design:** Targets external analytical warehouses (`Snowflake`, `BigQuery`, `Databricks`, `Postgres`) without native transactional DB-per-worktree branching.
* **Metered platform features:** State-aware orchestration and enterprise governance pull teams toward proprietary `dbt Cloud` billing tiers.
* **No Cargo embedding fit:** Even though `v2.0` is Rust, linking warehouse adapters, Jinja/macro state, and fast-moving release trains inside `srxd` adds massive bloat.
* **Plaintext `profiles.yml` risk:** Traditional dbt credential setups place warehouse secrets in local YAML files vulnerable to accidental reads by unsandboxed agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Industry-standard SQL DAG compilation, model/source lineage, and test contracts for analytics teams.
* Both `dbt OSS` `v2.0` and `dbt-mcp` are `Apache-2.0` when pinned explicitly—avoiding `ELv2` conflicts.
* Rust `v2.0` engine plus `Parquet`/`ADBC`/`Arrow` modernized performance dramatically.

### How Sharbh Outperforms or Uses It
* **Optional opaque leaf DAG `Interop`:** Invokes explicitly pinned `Apache-2.0` `dbt OSS` `v2.0` via CLI—never the proprietary standard installer—plus optional `dbt-mcp` behind `AgentPolicyGate`, `Cedar`, and the host egress proxy.
* **Zero Cargo coupling:** Keeps `dbt` strictly out-of-process so warehouse adapters and binary extras never enter `srxd`.
* **In-process local analytics:** Uses native `duckdb` inside `srx-index` for local trace and `Parquet` inspection with zero warehouse setup.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles or auto-installs proprietary `dbt` Fusion binaries under the `dbt Product Licensing Agreement`.
* Never ties core software-engineering DAG orchestration to warehouse-only SQL tooling.
* Keeps solo coding workflows 100% functional offline when `dbt` and cloud warehouses are absent.

---

## Primary Sources

* [dbt-labs/dbt GitHub repository](https://github.com/dbt-labs/dbt)
* [dbt-labs/dbt-mcp official MCP server](https://github.com/dbt-labs/dbt-mcp)
* [dbt v2.0 and licensing documentation](https://docs.getdbt.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
