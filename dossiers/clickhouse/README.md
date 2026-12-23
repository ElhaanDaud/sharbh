# ClickHouse

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ClickHouse/ClickHouse](https://github.com/ClickHouse/ClickHouse) *(`clickhouse.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **C++** (`CMakeLists.txt` `3.25+`) columnar real-time OLAP database management system (`MergeTree`, SQL, HTTP/native TCP, Arrow/Parquet)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ClickHouse** (`ClickHouse/ClickHouse`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ClickHouse/ClickHouse` | SPDX `Apache-2.0` | release `v26.8.73.10-lts` | stars `51,718` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `clickhouse-server`, `clickhouse-client`, and embedded single-binary `clickhouse-local` across Linux and macOS. |
| **TUI** | None | Interactive SQL REPL (`clickhouse-client`) only. |
| **Desktop GUI** | None | Headless database server and local CLI. |
| **IDE** | Partial | Root repo ships `.agents`, `.claude`, `.cursor`, `AGENTS.md`, and `.clangd` configs for AI-assisted development. |
| **Web** | Partial | Built-in HTTP SQL interface and Play UI for query execution; ClickHouse Cloud adds full web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `yandex/ClickHouse` redirects cleanly to `ClickHouse/ClickHouse` on GitHub.
* **Agent-aware monorepo:** Top-level tree includes `.agents`, `.claude`, `.cursor`, `AGENTS.md`, `AI_POLICY.md`, and `CITATION.cff`.
* **Monthly calendar releases:** Publishes rapid `vYY.MM.X.Y-stable` branches (`v26.12.4.14-stable`, `v26.11.28.15-stable`, pushed `2026-12-23`).
* **Local zero-server mode:** `clickhouse-local` executes analytical SQL directly over local Parquet/CSV/JSON files without starting `clickhouse-server`.

---

## Core Concepts and Technical Mechanisms

* **Columnar `MergeTree` storage engine:** Stores data sorted by primary key in compressed columnar parts with background merges, vectorized SIMD execution, and sparse indexing.
* **Real-time observability & log sink:** Heavily adopted backend for OpenTelemetry traces, logs, and metrics analytics alongside Prometheus and DuckDB.
* **Open-format interoperability:** Reads and writes Apache Parquet, Arrow, CSV, and JSON over HTTP (`8123`), native TCP (`9000`), and `clickhouse-local`.
* **High C++ build/memory footprint:** `CMakeLists.txt` (`3.25+`) manages a massive C++ monorepo with dozens of vendored `contrib/` libraries, unsuitable for embedding inside Sharbh core.
* **Rapid release cadence:** Ships frequent `stable` and `lts` calendar versions; empty GitHub release bodies point operators to `CHANGELOG.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local agent persistence lightweight in pure-Rust embedded SQLite (`srx-audit.db`) and interacts with ClickHouse (`Apache-2.0`) strictly as an optional out-of-process OLAP/telemetry `Interop` target.

```mermaid
flowchart LR
    Query["Analytics / OTel Repo Query"] --> Sbx["srx-sandbox (Read-Only User)"]
    Sbx -.->|"Optional TLS Interop (Apache-2.0)"| CH["ClickHouse v26.12 (MergeTree)"]
    CH --> Out["Bounded Result Rows + Audit Receipt"]
```

---

## Release Notes and Feature Evolution

* **`v26.12.4.14-stable` (`2026-12-22`, pushed `2026-12-23`, `51,713` stars, `Apache-2.0`):** Latest December 2026 stable release (details tracked in repository `CHANGELOG.md`).
* **`v26.11.28.15-stable` (`2026-12-22`):** Synchronized November 2026 stable maintenance release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build manifest (`CMakeLists.txt`):** `cmake_minimum_required(VERSION 3.25)`, `LICENSE` (`Apache-2.0`, Copyright 2016–2026 ClickHouse, Inc.).
* **Governance & policy:** `SECURITY.md`, `AI_POLICY.md`, `AGENTS.md`, `CONTRIBUTING.md`, `CHANGELOG.md`.
* **Runtime interfaces:** HTTP API (`:8123`), native TCP protocol (`:9000`), `clickhouse-client`, and `clickhouse-local`.

---

## Developer Workflow Analysis

1. **Read-only scoped roles:** Connect coding agents to ClickHouse using strictly read-only RBAC users with `max_execution_time` and `max_result_rows` quotas.
2. **Gate DDL/DML mutations:** Require explicit human sign-off before `DROP`, `TRUNCATE`, `ALTER`, or `INSERT` on shared analytics clusters.
3. **Require TLS on remote endpoints:** Refuse plaintext HTTP/TCP credentials against non-loopback servers.
4. **Keep Sharbh core pure Rust:** Never link C++ ClickHouse server code into Sharbh binaries.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `51,713` stars and `9,519` forks on `ClickHouse/ClickHouse` (`Apache-2.0`), release `v26.12.4.14-stable`.
* **Query benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **C++ attack surface & huge `contrib/` tree:** Massive C++ codebase with extensive third-party `contrib/` dependencies requires disciplined monthly patching.
* **Runaway query resource exhaustion:** Unbounded analytical scans across billions of rows can saturate cluster CPU/RAM unless guarded by server-side `max_execution_time` and `max_memory_usage` settings.
* **Default local user caution:** Unhardened self-hosted deployments risk exposing unauthenticated `default` HTTP (`8123`) endpoints if bound publicly.
* **User pain points:** High RAM/disk footprint for small developer laptops; heavy upgrade testing across monthly calendar releases; blank GitHub release bodies hinder rapid triage.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`51,713` stars), unmatched real-time columnar OLAP performance, `clickhouse-local` convenience, Parquet/Arrow parity, and `AGENTS.md`/`AI_POLICY.md`.
* **Weaknesses:** Huge C++ codebase and `contrib/` surface; resource-heavy server footprint; blank GitHub release bodies require reading `CHANGELOG.md`.
* **Opportunities:** Clean `Apache-2.0` `Interop` backend for Sharbh users operating large-scale observability, evaluation, or analytics workloads.
* **Threats:** Competes with `duckdb` (embedded local OLAP) and managed cloud data warehouses.

---

## Competitive Positioning and TCO

| Dimension | ClickHouse (`v26.12.4.14-stable`) | Sharbh Local State (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Implementation | C++ (`CMake 3.25+`) | Pure Rust (`Edition 2024`) |
| Workload class | Distributed real-time OLAP | Local ADE audit & session state |
| Local option | `clickhouse-local` binary | Embedded zero-daemon SQLite |
| Query safety | Server RBAC + quotas | Read-only scoped + row caps |
| Role in Sharbh | Optional analytics `Interop` | Native local persistence |

* **Operational TCO:** Avoids bundling a giant C++ OLAP server inside Sharbh while giving data/SRE teams first-class optional `Interop`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data / observability engineer:** Wants sub-second SQL analytics over terabytes of logs, traces, metrics, and Parquet files.
* **SRE operator:** Wants predictable `MergeTree` compression and calendar-versioned stable releases (`v26.12.4.14-stable`).
* **Security team:** Wants read-only scoped query users, TLS enforcement, and strict row/memory/timeout limits for agent queries.
* **Switching costs:** High for production `MergeTree` schemas and SQL pipelines; zero for Sharbh core because ClickHouse remains optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in ClickHouse (`v26.12`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Plaintext `default` HTTP auth (`:8123`) | Require TLS + named RBAC accounts |
| **Tampering** | Agent runs `DROP`/`ALTER` on cluster | Read-only default + human gate for writes |
| **Repudiation** | Unattributed ad-hoc SQL queries | Log query digest + user in `srx-audit.db` |
| **Information Disclosure** | Full table dump leaks PII/tokens | Enforce `max_result_rows` + redact output |
| **Denial of Service** | Unbounded scan exhausts cluster RAM | Require `max_execution_time` + mem cap |
| **Elevation of Privilege** | Unsafe table functions (`url`/`file`) | Disable dangerous functions in agent role |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent runs `SELECT *` on billion-row table | OOM / flooded context | High | Row/time quota | Set `max_result_rows` + `max_execution_time` |
| Public `:8123` lacks TLS/password | Cluster data leak | Critical | Bind/auth lint | Block unauthenticated remote URLs |
| Dangerous `file()`/`url()` table fn enabled | SSRF / local read | High | Role audit | Deny external table fns for agent roles |
| Unreviewed DDL mutates production table | Data loss | Critical | Write gate | Require explicit human confirmation |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineers, observability/SRE teams, and enterprises running high-volume real-time analytics, logs, and AI eval stores. |
| **Positioning & Messaging** | Markets "a real-time analytics database management system" (`clickhouse.com`, `v26.12`) combining columnar speed and open formats under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `ClickHouse/ClickHouse` (`51,713` stars), apt/yum/brew binaries, Docker, `clickhouse-local`, and ClickHouse Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` server (`$0`) paired with commercial ClickHouse Cloud SaaS. Cloud pricing tiers and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-source PLG adoption for log/analytics pain points converting high-scale operators to managed ClickHouse Cloud. |
| **Ecosystem, Partnerships & Moats** | Iconic `MergeTree` speed, OpenTelemetry ecosystem pull, massive community (`51,713` stars, `9,519` forks), and Parquet/Arrow support. |
| **Retention, Expansion & Risks** | Deep SQL/schema stickiness drives high retention; `duckdb` competes on lightweight embedded laptop analytics. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external ClickHouse (`Apache-2.0`) and `clickhouse-local` as optional analytics `Interop` while keeping Sharbh core pure Rust and lightweight.
* **Zero-lock-in land-and-expand path:** Let data teams keep existing `MergeTree` clusters while Sharbh runs bounded, audited read-only SQL checks inside `srx-sandbox`.
* **Boundary messaging:** Require TLS, named read-only roles, `max_execution_time`/`max_result_rows` caps, and disabled `file()`/`url()` table functions for agents (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes ClickHouse Effective Today

* Delivers `Apache-2.0` real-time columnar OLAP (`51,713` stars, `v26.12.4.14-stable`), `MergeTree` efficiency, Parquet/Arrow interoperability, `clickhouse-local`, and `AGENTS.md` readiness.

### How Sharbh Outperforms or Uses It

* **Optional OLAP `Interop`:** Connects safely via read-only scoped roles with query-row, memory, and timeout caps.
* **Lightweight local default:** Keeps Sharbh's own workstation state fast and tiny inside embedded pure-Rust `srx-audit.db`.
* **Safety guardrails:** Requires TLS on remote URLs and blocks dangerous `file()`/`url()` table functions for agent queries.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking a massive C++ OLAP server and `contrib/` tree into local developer tooling.
* Allowing unbounded `SELECT *` scans or destructive DDL without human sign-off.
* Exposing default unauthenticated HTTP database endpoints.

---

## Primary Sources

* [ClickHouse/ClickHouse Repository (Apache-2.0)](https://github.com/ClickHouse/ClickHouse)
* [ClickHouse Official Website](https://clickhouse.com)
* [ClickHouse `CMakeLists.txt`](https://github.com/ClickHouse/ClickHouse/blob/master/CMakeLists.txt)
* [ClickHouse `v26.12.4.14-stable` Release](https://github.com/ClickHouse/ClickHouse/releases/tag/v26.12.4.14-stable)

---

## Cross-References

* [Valkey Dossier](../valkey/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
