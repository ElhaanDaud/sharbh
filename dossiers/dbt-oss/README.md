# dbt OSS v2.0 + `dbt-mcp`

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dbt-labs/dbt](https://github.com/dbt-labs/dbt)
* **Access & License:** `dbt OSS` v2.0 **Apache-2.0** *(mid-2026 merge of former ELv2 `dbt-fusion` back into `dbt-core`)*; default standard `dbt` distribution governed by **proprietary dbt Product Licensing Agreement** *(excluded)*; `dbt-labs/dbt-mcp` **Apache-2.0**
* **Language / Stack:** Pure Rust (`v2.0` / `dbt OSS` compiler & execution engine; legacy `v1.x` was Python), `Parquet` local artifacts, `ADBC`/`Arrow` adapters, companion `dbt-mcp` server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dbt OSS v2.0 + `dbt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/dbt` | SPDX `Apache-2.0` | release `v2.0.15` | stars `14,330` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dbt` / `dbt OSS` CLI (`run`, `test`, `compile`, `build`, `ls`, `docs`) plus `dbt-mcp`. |
| **TUI** | None | Structured CLI status output; no interactive TUI. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | Official proprietary IDE/`LSP` ships outside `dbt OSS`; OSS pairs editors + `dbt-mcp`. |
| **Web** | Partial | Static local docs site; hosted platform is paid `dbt Cloud`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Installer license footgun:** Default `pip install dbt` pulls the proprietary `dbt Product Licensing Agreement` build—pin `dbt OSS` (`Apache-2.0`) explicitly.
* **Per-release delta audit:** Check feature gaps between `Apache-2.0` `dbt OSS` and proprietary `dbt` on each minor bump.
* **Warehouse profiles:** Reads `~/.dbt/profiles.yml` for DSNs; keep plaintext cloud keys out of repo-local files.
* **Local offline target:** Pairing `dbt OSS` with `DuckDB` runs compilation and `dbt test` offline at zero warehouse cost.

---

## Core Concepts and Technical Mechanisms

`dbt OSS` (`v2.0.15`, `Apache-2.0`, `14,317` stars) is the `Rust` rewrite of `dbt` uniting archived `ELv2` `dbt-fusion` back into `dbt-core` with `Parquet` artifacts, `ADBC`/`Arrow` adapters, and `Apache-2.0` `dbt-mcp`.

* **Mid-`2026` `v2.0` relicensing:** Archived `ELv2` `dbt-fusion`, merged its `Rust` core into `dbt-core`, and relicensed `dbt OSS` `Apache-2.0`.
* **Dual-distribution split:** Keeps `dbt OSS` `Apache-2.0` separate from proprietary default `dbt` (`Product Licensing Agreement`, not `BSL`).
* **`Rust` `SQL` compiler:** Replaces `Python` `dbt-core v1.x` parsing with fast cross-dialect `Rust` compilation.
* **`Parquet` local artifacts:** Emits compact `Parquet` artifacts instead of huge `JSON`-only manifests on large DAGs.
* **`ADBC`/`Arrow` adapters:** Streams columnar warehouse data over Apache Arrow Database Connectivity (`ADBC`).
* **DAG & lineage graph:** Resolves `ref()`/`source()` `SQL` deps into execution graphs with schema tests and contracts.
* **`dbt-mcp` (`Apache-2.0`):** Exposes metadata, model logic, lineage, and semantic layers across `dbt Core`, `v2`, and `Platform`.
* **Proprietary IDE/lineage:** Deep official `LSP` and column-level lineage sit inside the proprietary `dbt` build.
* **Metered `dbt State` tier:** State-aware orchestration connects to paid `dbt Cloud` tiers.
* **Opaque external DAG:** Owns macro expansion and warehouse state externally rather than linking inside `srxd`.

```mermaid
flowchart LR
  Models["SQL Models + Macros (ref / source)"] --> Engine["dbt OSS v2.0 (Rust, Apache-2.0)"]
  Engine --> Art["Parquet Artifacts + Lineage Graph"]
  Engine --> ADBC["ADBC / Arrow Adapters"]
  ADBC --> WH["DuckDB (Local) / Snowflake / BigQuery / Postgres"]
  MCP["dbt-mcp Server (Apache-2.0)"] --> Art
  MCP --> Agent["Coding Agent (Sharbh srx-mcp)"]
```

---

## Release Notes and Feature Evolution

* **`dbt-fusion` -> `dbt OSS v2.0` merge (mid-`2026`):** Archived `ELv2` `dbt-fusion`, merged `Rust` engine into `dbt-core` under `Apache-2.0`.
* **`v2.0.15` (`14,317` stars, pushed `2026-12-19`):** Active `Apache-2.0` release with `Parquet` artifacts, `ADBC`/`Arrow`, and `dbt-mcp`.
* **Sharbh intake status (verified `2026-12-20`):** Optional opaque leaf **`Interop`** for explicitly pinned `Apache-2.0` `dbt OSS` only.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Path | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `dbt OSS` (`v2.0.15`) | Binary | Explicit `Apache-2.0` build | Verified before invocation |
| `dbt-mcp` | `MCP` server | `Apache-2.0` lineage/metadata | Behind `AgentPolicyGate` |
| `~/.dbt/profiles.yml` | Auth/DSN | Warehouse credentials | Sealed off untrusted workers |
| `DuckDB` adapter | Local target | Offline `dbt test` execution | Routine CI smoke mode |
| Default `pip install dbt` | Installer | Proprietary `PLA` binary | Blocked by SBOM gate |

---

## Developer Workflow Analysis

1. **Pin `Apache-2.0` `dbt OSS`:** Confirm binary is `dbt OSS` `v2.0`, never the proprietary `PLA` installer.
2. **Test offline on `DuckDB`:** Run `dbt compile`/`build`/`test` locally offline at zero cloud spend.
3. **Attach `dbt-mcp` safely:** Wire `Apache-2.0` `dbt-mcp` behind `AgentPolicyGate`, `Cedar`, and host egress proxy.
4. **Isolate `profiles.yml`:** Keep cloud warehouse secrets out of repo files and sandbox worker envs.
5. **Use native `duckdb` locally:** Trace and `Parquet` queries inside `srx-index` need zero `dbt` setup.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `14,317` GitHub stars, release `v2.0.15`, pushed `2026-12-19`, license `Apache-2.0` (`dbt-labs/dbt`).
* **Engine transition:** Moving from `Python v1.x` to `Rust v2.0` speeds up multi-thousand-model parses; Sharbh has no local `v2.0.15` vs. `v1.x` benchmark (`Unmeasured`).
* **Local eval pairing:** Pairs with `dbt-labs/ade-bench` on local `DuckDB` targets.

---

## Security Posture, CVEs, and User Pain Points

* **Default binary license trap:** Standard installs pull proprietary `dbt Product Licensing Agreement` binaries instead of `Apache-2.0` `dbt OSS`.
* **Warehouse-centric design:** Targets external warehouses without native transactional DB-per-worktree branching.
* **Metered platform upsell:** State-aware orchestration steers teams toward paid `dbt Cloud`.
* **No Cargo embedding fit:** Even in `Rust`, linking adapters and macro state bloats `srxd`.
* **Plaintext `profiles.yml` risk:** Classic configs store warehouse creds on disk readable by unsandboxed agents.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2.0.15` as of `2026-12-20`; `PLA` installer drift and `profiles.yml` leaks stay key risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Industry-standard `SQL` DAG/lineage (`14,317` stars, `v2.0.15`); `Apache-2.0` `Rust` core + `dbt-mcp`; `Parquet`/`ADBC`/`Arrow`. |
| **Weaknesses** | Default installer ships proprietary `PLA`; warehouse-only scope; `profiles.yml` plaintext creds; no Cargo embedding fit. |
| **Opportunities** | Run pinned `dbt OSS` + `dbt-mcp` as opaque leaf DAG `Interop` tested via `ade-bench` (`FF-DB-006`). |
| **Threats** | Accidental proprietary `PLA` binary bundling and unsandboxed agents reading `~/.dbt/profiles.yml`. |

### Strategic Takeaways

* **SO:** Invoke explicitly pinned `Apache-2.0` `dbt OSS v2.0` and `dbt-mcp` out-of-process behind `AgentPolicyGate` and `Cedar` (`FF-DB-006`).
* **WO:** Keep `dbt` outside Cargo and use native `duckdb` inside `srx-index` for local `Parquet`/trace queries (`ADR-0001`, `ADR-0002`).
* **ST:** Reject proprietary `PLA` installers in SBOM gates and block worker reads of `~/.dbt/profiles.yml` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never tie core software DAG orchestration to warehouse-only `SQL` tooling (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `dbt OSS v2.0` (`Apache-2.0` `Interop`) | Proprietary `dbt` (`PLA`) | `Sharbh` Local `duckdb` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | Proprietary `PLA` / Cloud | `MIT` core (`$0`) | Clean OSS only |
| **Idle Footprint** | On-demand `Rust` CLI | Same + paid LSP/Cloud | In-process `duckdb` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline with `DuckDB` | Cloud features gated | Full `AirgapLocal` | Local-first |
| **Artifact Format** | `Parquet` + `ADBC`/`Arrow` | Same + column lineage | Native `Parquet`/SQLite | Zero JSON bloat |
| **Sharbh Status** | Pinned leaf CLI `Interop` | Excluded from core | Built-in analytics | Zero Cargo link |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Analytics Engineer** | Compile large `dbt` DAGs fast. | `pip install` pulls `PLA`. | Zero; pin `dbt OSS v2.0`. | `dbt-mcp` + `ade-bench`. |
| **Legal / Compliance** | Avoid `PLA` / `ELv2` binaries. | Dual-distribution confusion. | Zero; SBOM binary gate. | Verified `Apache-2.0`. |
| **Solo Developer** | Query local `Parquet` offline. | Warehouse setup feels heavy. | Zero; `duckdb` in `srx-index`. | Zero external tools. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | `PLA` build masquerades as OSS. | Explicit version/license check. | Pin verified `dbt OSS` digest. |
| **Tampering** | Agent alters `ref()`/`source()` tests. | `dbt test` contract checks. | Run grading via `ade-bench` / oracle. |
| **Repudiation** | Disputed warehouse model build. | `Parquet` run artifacts. | Record artifact hash in receipt. |
| **Information Disclosure** | Worker reads `~/.dbt/profiles.yml`. | `srx-sandbox` path deny. | Seal cloud DSNs in host proxy. |
| **Denial of Service** | Cloud query burns warehouse bill. | `DuckDB` local default. | Set query timeouts & row caps. |
| **Elevation of Privilege** | Broad warehouse role abused. | Least-privilege profile role. | Require `Cedar` for prod target. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Proprietary `PLA` binary pulled** | Critical | High | License / SBOM breach | Installer / SBOM gate | Swap to pinned `Apache-2.0` OSS. |
| **Agent reads `~/.dbt/profiles.yml`** | Critical | Medium | Warehouse cred theft | Sandbox path deny | Rotate creds; proxy tokens. |
| **Cloud bill spike in prod run** | High | Medium | Unexpected compute spend | Target policy check | Test on local `DuckDB` first. |
| **OSS vs. `PLA` feature gap** | Low | Medium | Missing column lineage | Release delta audit | Document OSS-only CI flags. |
| **Absent `dbt` on non-data laptop** | Low | High | Skipped analytics check | `srx doctor` probe | Core ADE runs offline without it. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Analytics engineers, data platform teams, and legal-conscious enterprises who build `SQL` transformation DAGs across `DuckDB`, `Snowflake`, `BigQuery`, and `Postgres`. |
| **Positioning & Messaging** | Markets `dbt OSS` (`v2.0.15`) as the `Apache-2.0` pure-`Rust` `dbt` engine (merged from archived `ELv2` `dbt-fusion`) paired with `Apache-2.0` `dbt-mcp`, `Parquet` manifests, and `ADBC`/`Arrow`. |
| **Distribution & Acquisition Channels** | Massive analytics install base (`14,330` stars snapshot on `dbt-labs/dbt`), `docs.getdbt.com`, `dbt-labs/dbt-mcp`, `ade-bench` evaluations, and `pip` / binary channels. |
| **Pricing, Packaging & Monetization** | `dbt OSS` and `dbt-mcp` are free `Apache-2.0`. Default `pip install dbt` pulls proprietary `Product Licensing Agreement` builds tied to paid `dbt Cloud` (`Undisclosed` tiers in dossier). |
| **Sales Motion & Adoption Loop** | Open-core land-and-expand: adopt local `SQL` `ref()`/`source()` DAGs and `DuckDB` tests, then attach `dbt-mcp`. Upsell paths steer teams toward proprietary IDE `LSP`, column lineage, and `dbt State`. |
| **Ecosystem, Partnerships & Moats** | Industry-standard `ref()`/`source()` lineage semantics, `Arrow`/`ADBC` warehouse adapters, fast `Rust v2.0` DAG parses, and deep warehouse vendor integrations. |
| **Retention, Expansion & Risks** | Dual-distribution `PLA` installer confusion, plaintext `~/.dbt/profiles.yml` secrets, lack of DB-per-worktree branching, and warehouse-centric upsell friction. |

### Sharbh Counter-GTM Playbook

* **Optional analytics bridge:** Invoke explicitly SBOM-verified, pinned `Apache-2.0` `dbt OSS v2.0` and `dbt-mcp` out-of-process behind `AgentPolicyGate`, `Cedar`, and host egress proxies (`FF-DB-006`, `ADR-0001`, `ADR-0004`).
* **Zero-lock-in native workflow:** Keep `dbt` outside Cargo and run native `duckdb` inside `srx-index` for local `Parquet` and trace queries with zero warehouse setup (`ADR-0002`, `ADR-0003`, `ADR-0005`–`ADR-0008`).
* **Optional-tool boundary:** Block proprietary `PLA` binaries in SBOM gates, seal `~/.dbt/profiles.yml` away from sandboxed workers, and keep core software DAGs independent of warehouse `SQL` tools.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Industry-standard `SQL` DAG compilation, model/source lineage, and test contracts for analytics teams.
* Both `dbt OSS v2.0` and `dbt-mcp` carry `Apache-2.0` when pinned explicitly—zero `ELv2` conflicts.
* `Rust v2.0` engine plus `Parquet`/`ADBC`/`Arrow` raised compile and data-stream speed sharply.

### How Sharbh Outperforms or Uses It

* **Optional opaque leaf DAG `Interop`:** Calls explicitly pinned `Apache-2.0` `dbt OSS v2.0` via CLI—never the proprietary standard installer—plus optional `dbt-mcp` behind `AgentPolicyGate`, `Cedar`, and the host egress proxy (`ADR-0001`, `ADR-0004`, `FF-DB-006`).
* **Zero Cargo coupling:** Keeps `dbt` out-of-process so warehouse adapters and binary extras stay out of `srxd` (`ADR-0002`, `ADR-0006`).
* **In-process local analytics:** Uses native `duckdb` inside `srx-index` for local trace and `Parquet` inspection with zero warehouse setup (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundle or auto-install proprietary `dbt` Fusion binaries under the `dbt Product Licensing Agreement`.
* Never tie core software DAG orchestration to warehouse-only `SQL` tooling.
* Solo coding workflows stay 100% functional offline when `dbt` and cloud warehouses are absent.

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
