# WrenAI

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [Canner/WrenAI](https://github.com/Canner/WrenAI)
* **Access & License:** Path-based multi-licensing: `core/**`, `sdk/**`, `skills/**`, `examples/**`, and root files **`Apache-2.0`**; `docs/**` **`CC-BY-4.0`**; repository root preemptively ships **`LICENSE-AGPL-3.0`** reserved for potential future or specialized modules
* **Language / Stack:** Rust (`wren-core` built on Apache DataFusion) + Python (`wrenai` CLI/SDK, PyO3, FastAPI, Hamilton, LanceDB/ONNX memory) + TypeScript/Next.js (`wren-ui`) + `mcp-server`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **WrenAI** (`Canner/WrenAI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Canner/WrenAI` | SPDX `NOASSERTION` | release `wren-v0.19.0` | stars `18,595` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wrenai` Python CLI/SDK for `MDL` authoring, validation, and engine execution. |
| **TUI** | None | No full-screen TUI workspace; browser UI serves interactive workflows. |
| **Desktop GUI** | None | No native desktop GUI; runs locally via containers and web UI. |
| **IDE** | Partial | Connects to coding agents through `mcp-server` (`Claude Code`, `Cursor`, compatible MCP clients). |
| **Web** | Full | `wren-ui` Next.js GenBI dashboard for semantic modeling, Q&A, and chart views. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Browser web UI works on tablets outside desktop-first workflows. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Consolidated monorepo:** Absorbed the formerly standalone `wren-engine` codebase into `Canner/WrenAI` under `core/**`.
* **License audit rule:** Per-path `LICENSE` manifests override GitHub's `NOASSERTION` SPDX summary; check every subtree before reuse of any artifact.
* **Warehouse connectors:** Connects through DataFusion dialects across 22+ SQL sources (`Postgres`, `DuckDB`, `Snowflake`, `BigQuery`, `ClickHouse`, `MySQL`, others).
* **Local `MCP` bridge:** Exposes `MDL` schema lookup and SQL dry-run validation tools through `mcp-server`.

---

## Core Concepts and Technical Mechanisms

WrenAI (`wren-v0.19.0`, which merged the formerly separate `wren-engine`) delivers a semantic layer, Text-to-SQL engine, and `MCP` context server over analytical and transactional warehouses.

* **Modeling Definition Language (`MDL`):** Stores logical models, joins, calculated fields, metrics, and dimensions in Git-friendly `YAML`/`JSON` separate from physical schemas.
* **Rust semantic engine (`wren-core`):** Builds on `Apache DataFusion` (`Apache-2.0`) to analyze `MDL`, optimize plans, and emit dialect SQL for 22+ databases.
* **Native `MCP` server (`mcp-server`):** Lets coding and data agents discover semantic models, validate SQL, and run safe queries.
* **Python orchestration stack:** Wraps `wren-core` through `PyO3` beside `FastAPI`, `Hamilton` pipelines, and `LanceDB`/`ONNX` memory indexing.
* **Next.js GenBI UI (`wren-ui`):** Offers a browser workspace for `MDL` editing, generated charts, and business-context curation.
* **Consolidated `core/**` monorepo:** Absorbed the formerly separate `wren-engine` crate into `Canner/WrenAI` under `core/**`.
* **Path-based license split:** Maps `core/**`, `sdk/**`, `skills/**`, and `examples/**` to `Apache-2.0`, `docs/**` to `CC-BY-4.0`, and holds `LICENSE-AGPL-3.0` at root.
* **Dialect rewrite pipeline:** Translates one canonical `MDL` query into `Postgres`, `DuckDB`, `Snowflake`, `BigQuery`, `ClickHouse`, or `MySQL` SQL.
* **SQL dry-run verification:** Exposes validation endpoints through `mcp-server` so agents check syntax and column names before live execution.
* **Agent-friendly abstraction:** Shields LLMs from cryptic physical column names and ad-hoc joins through version-controlled `MDL` definitions.
* **Duplicate memory risk:** Bundled `LanceDB`/`ONNX` stores sit outside Sharbh's unified `srx-index.db` knowledge store.

```mermaid
flowchart LR
  Agent["srx-agent / Data Workflow"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> MCP["External WrenAI mcp-server (Out-of-Process)"]
  MCP --> Core["wren-core (Rust / Apache DataFusion / MDL)"]
  Core --> DB["External Warehouses (22+ SQL Dialects)"]
  Local["Local Analytics"] --> Duck["srx-index + duckdb (No Python / Next.js)"]
```

---

## Release Notes and Feature Evolution

* **`wren-engine` monorepo merge:** Moved standalone `wren-engine` into `Canner/WrenAI` under `core/**` with `Apache-2.0` subtree licensing.
* **`wren-v0.19.0` (`18,589` stars, pushed `2026-12-18`):** Active release with `MDL` semantic modeling, `mcp-server`, `PyO3` bindings, and 22+ database dialects (`SPDX NOASSERTION`).
* **Sharbh intake status (verified `2026-12-20`):** Permanent out-of-process `MCP` **`Interop`** target behind read-only `Cedar` gates and path-based license quarantine.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `MDL` `YAML`/`JSON` files | Repo | Defines logical models, joins, metrics | Version-controlled schema input |
| `mcp-server` transport | Agent IPC | Exposes `MDL` discovery and SQL dry-run | Out-of-process `srx-mcp` `Interop` |
| Warehouse DSN / creds | Env / secret | Connects to 22+ SQL engines | Sealed in host egress proxy |
| `LICENSE-AGPL-3.0` path | Legal gate | Root reserved copyleft license file | Blocked from Cargo / release graphs |
| `LanceDB`/`ONNX` store | Memory | Optional local retrieval index | Skipped in favor of `srx-index` |

---

## Developer Workflow Analysis

1. **Author `MDL` models:** Data team commits logical joins, metrics, and descriptions in Git-tracked `YAML`/`JSON`.
2. **Audit license paths:** Automated checks confirm zero `AGPL-3.0` paths enter build graphs or release bundles.
3. **Attach `mcp-server` externally:** Sharbh connects out-of-process through `AgentPolicyGate` with read-only `Cedar` rules.
4. **Dry-run and query safely:** Agents validate generated SQL before read-only execution through the host egress proxy.
5. **Run local queries direct:** Solo analytical queries execute directly in `duckdb` inside `srx-index` without `FastAPI` or `Next.js`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `18,589` GitHub stars, release `wren-v0.19.0`, pushed `2026-12-18`, SPDX `NOASSERTION` (`Canner/WrenAI` multi-licensed tree).
* **Dialect breadth:** Targets 22+ database dialects through `wren-core` and `Apache DataFusion`.
* **Benchmark note:** Sharbh holds no measured Text-to-SQL accuracy or latency comparison between `WrenAI` `MDL` queries and direct `duckdb` schema introspection (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Heavy full-stack deployment:** Full suite stacks Rust (`wren-core`), Python (`PyO3`, `FastAPI`, `Hamilton`, `LanceDB`/`ONNX`), and TypeScript/Next.js (`wren-ui`).
* **`AGPL-3.0` path-audit burden:** Root-level `LICENSE-AGPL-3.0` adds ongoing license-drift risk on upstream updates unless automated path gates block copyleft code.
* **Read/write SQL blast radius:** Privileged warehouse credentials let hallucinated queries mutate production tables or expose PII without read-only guards.
* **Duplicate memory stores:** Bundled `LanceDB`/`ONNX` indexing splits local vector state outside `srx-index.db`.
* **Warehouse egress exposure:** Cloud credentials must stay inside the host egress proxy rather than agent subprocess environments.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `wren-v0.19.0` as of `2026-12-20`; SQL privilege scope and path-license drift dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`18,589` stars, `wren-v0.19.0`); Git-friendly `MDL`; Rust `Apache DataFusion` core; 22+ SQL dialects; native `mcp-server`. |
| **Weaknesses** | Heavy Rust + Python + Next.js + `LanceDB` stack; root `LICENSE-AGPL-3.0` creates `NOASSERTION` audit friction. |
| **Opportunities** | External `MCP` attachment behind read-only `Cedar` rules for teams with existing warehouse `MDL` investments (`FF-DB-001`). |
| **Threats** | Upstream `AGPL-3.0` scope creep into core paths and privileged Text-to-SQL mutations or PII leaks. |

### Strategic Takeaways

* **SO:** Connect existing `WrenAI` `mcp-server` deployments out-of-process behind `AgentPolicyGate` and read-only `Cedar` policies (`FF-DB-001`).
* **WO:** Keep local analytical workflows on zero-Python `duckdb` inside `srx-index` (`ADR-0001`, `ADR-0002`).
* **ST:** Gate upstream updates with automated per-path license audits that reject `AGPL-3.0` code (`ADR-0006`).
* **WT:** Never bundle `FastAPI`, `Hamilton`, `LanceDB`, or `wren-ui` inside Sharbh's `MIT` binary distribution.

---

## Competitive Positioning and TCO

| Dimension | `WrenAI` (`NOASSERTION` `Interop`) | Direct `duckdb` / `SQL` CLI | `Sharbh srx-index` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Multi-license (`Apache-2.0` + `AGPL-3.0` root) | `MIT` (`$0` OSS) | `MIT` core (`$0`) | Clean `MIT` core |
| **Idle Footprint** | Rust + Python + Next.js + `LanceDB` | Single local process | Zero extra services | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local possible; heavy containers | Full offline | Full `AirgapLocal` default | Local-first |
| **Semantic Layer** | Versioned `MDL` across 22+ dialects | Raw table schemas | Local `tree-sitter` + `duckdb` | Safe grounding |
| **Sharbh Status** | Optional `MCP` `Interop` | Separate `Interop` | Built-in local index | Out-of-process |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Data Engineer** | Give agents accurate business metrics. | Raw schemas confuse Text-to-SQL. | Zero; keep existing `MDL` YAML. | External `mcp-server` bridge. |
| **Legal / Compliance** | Avoid accidental `AGPL-3.0` taint. | Root `LICENSE-AGPL-3.0` triggers review. | Low; isolate out-of-process. | Automated path-license quarantine. |
| **Solo Developer** | Query local Parquet/CSV fast. | Python + Next.js stack wastes RAM. | Zero; call `duckdb` direct. | Zero-daemon `srx-index` flow. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `MCP` server spoofs warehouse. | Configured local/TLS endpoint. | Pin `mcp-server` binary/host in `srx-mcp`. |
| **Tampering** | Hallucinated SQL writes prod tables. | `MCP` dry-run validation. | Enforce read-only DB role + `Cedar`. |
| **Repudiation** | Untracked agent warehouse query. | Warehouse query logs. | Emit `VerificationEnvelope` query digest. |
| **Information Disclosure** | Text-to-SQL dumps PII columns. | `MDL` field scoping. | Mask sensitive columns + egress proxy. |
| **Denial of Service** | Unbounded scan spikes warehouse bill. | Engine plan optimization. | Enforce row limits and timeouts. |
| **Elevation of Privilege** | Agent reads raw warehouse DSN. | Env-var isolation option. | Seal DSN inside host egress proxy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` path enters build graph** | Critical | Medium | License policy breach | Path-license CI gate | Block commit and stay out-of-process. |
| **Privileged SQL mutates prod data** | Critical | Medium | Production data loss | Read-only DB role error | Enforce read-only creds + `Cedar`. |
| **Prompt injection leaks warehouse PII** | High | Medium | Sensitive data egress | Egress proxy policy | Restrict `MDL` fields + redact output. |
| **Stale `MDL` miscalculates metrics** | Medium | High | Wrong analytical report | `MDL` Git diff review | Require dry-run tests on schema PRs. |
| **Full-stack container memory bloat** | Low | High | Laptop RAM exhaustion | `srx doctor` check | Run local analytics on `duckdb`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineers, BI leads, and AI platform teams at organizations with active SQL warehouses across 22+ dialects. |
| **Positioning & Messaging** | Frames `WrenAI` (`wren-v0.19.0`) as an `MDL`-driven semantic layer that translates natural language into accurate warehouse SQL through `mcp-server`. |
| **Distribution & Acquisition Channels** | Open-source GitHub discovery (`Canner/WrenAI`, `18,595` stars), `wrenai` Python CLI/SDK, `wren-ui` Next.js containers, and MCP bridges for `Claude Code` and `Cursor`. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` (`core/**`, `sdk/**`, `skills/**`, `examples/**`) and `CC-BY-4.0` (`docs/**`) OSS tree; root `LICENSE-AGPL-3.0` reserves copyleft scope; commercial pricing `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve container or CLI install, author Git-tracked `MDL` `YAML`/`JSON`, preview charts in `wren-ui`, then attach `mcp-server` to AI agents. |
| **Ecosystem, Partnerships & Moats** | Merges Rust `wren-core` (`Apache DataFusion`) with 22+ connectors (`Postgres`, `DuckDB`, `Snowflake`, `BigQuery`, `ClickHouse`, `MySQL`) and `PyO3`/`FastAPI`/`Hamilton`. |
| **Retention, Expansion & Risks** | Git-versioned `MDL` files create workflow stickiness, while root `LICENSE-AGPL-3.0` (`NOASSERTION` SPDX), heavy multi-runtime containers, and `LanceDB`/`ONNX` sprawl slow adoption. |

### Sharbh Counter-GTM Playbook

* **Optional `MCP` bridge compatibility:** Position `WrenAI` as an optional out-of-process `Interop` connector (`FF-DB-001`) for warehouse `MDL` repositories. Route all calls through `AgentPolicyGate` and read-only `Cedar` rules.
* **Zero-lock-in local analytics path:** Land teams on zero-Python `duckdb` execution inside `srx-index` (`ADR-0001`, `ADR-0002`, `ADR-0003`). Solo queries run locally without `FastAPI`, `Hamilton`, `LanceDB`, or `wren-ui`.
* **License-clean boundary messaging:** Keep `WrenAI` external and quarantine `LICENSE-AGPL-3.0` paths with CI gates (`ADR-0006`, `ADR-0008`). Sharbh's `Apache-2.0` core stays lightweight and copyleft-free.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Git-friendly `MDL` `YAML` models separate logical business definitions from noisy physical schemas for AI agents.
* `wren-core` applies practical semantic SQL translation on top of permissive `Apache DataFusion` (`Apache-2.0`).

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** Data teams on WrenAI attach its `mcp-server` externally behind `AgentPolicyGate`, `Cedar` read-only rules, and the host egress proxy (`ADR-0001`, `ADR-0005`, `FF-DB-001`).
* **Strict license quarantine:** Treats per-path manifests as authoritative and blocks any `AGPL-3.0` path from Cargo graphs or release artifacts (`ADR-0006`).
* **Lightweight local analytics:** Runs local analytical queries straight through `duckdb` inside `srx-index` with zero `FastAPI`, `Hamilton`, `LanceDB`, or `Next.js` containers (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No bundled Rust + Python + Next.js + `LanceDB` full-stack deployment inside Sharbh.
* No ingestion of repositories that hold `LICENSE-AGPL-3.0` without automated per-path license gates.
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
