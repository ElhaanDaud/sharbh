# Meilisearch

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [meilisearch/meilisearch](https://github.com/meilisearch/meilisearch) *(`www.meilisearch.com`)*
* **Access & License:** Source-available split license — **MIT AND OpenLDAP AND BUSL-1.1** (`LICENSE-EE` Business Source License 1.1 for Enterprise Edition modules)
* **Language / Stack:** **Rust** (`edition = "2021"`) HTTP search engine and hybrid vector API (`Cargo.toml`, `crates/meilisearch`, `crates/milli`, `crates/index-scheduler`, `config.toml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Meilisearch** (`meilisearch/meilisearch`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meilisearch/meilisearch` | SPDX `NOASSERTION` | release `v1.60.2` | stars `60,283` | pushed `2026-12-21` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `meilisearch` HTTP server binary plus `crates/meilitool` offline maintenance tool. |
| **TUI** | None | Headless daemon and REST API (`localhost:7700`). |
| **Desktop GUI** | None | Server binary; no native desktop GUI. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Built-in browser preview/search UI in development mode plus Meilisearch Cloud SaaS. |
| **Mobile** | None | Client SDKs only; no native mobile app. |
| **Tablet** | None | Client SDKs only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Misleading README badge vs root `LICENSE`:** README links a green `MIT` shield, whereas root `LICENSE` states `SPDX-License-Identifier: MIT AND OpenLDAP AND BUSL-1.1` and `Cargo.toml` sets `license = "MIT"`.
* **`LICENSE-EE` commercial gate:** Marks `enterprise_editions` modules/folders under `Business Source License 1.1`, allowing non-production testing/evaluation only; production requires a commercial license until changing to `MIT` four years after publication.
* **`heed` OpenLDAP notice:** Root `LICENSE` notes that the LMDB connector (`heed`) carries an additional `OpenLDAP` license (`LICENSE-OPENLDAP`).
* **Experimental embedder flag (`v1.60.0`):** Adds runtime experimental feature `ignoreEmbedderFailure` to ignore rendering or embedding errors during indexing when set to `true`.

---

## Core Concepts and Technical Mechanisms

* **LMDB-backed search engine core:** `crates/milli` powers typo-tolerant full-text search, attribute facets, geosearch, and hybrid vector search over memory-mapped storage.
* **Asynchronous task queue:** `crates/index-scheduler` serializes document ingestion, deletion, and index rebuild jobs independently of HTTP read traffic.
* **Structured filter parser:** `crates/filter-parser` parses attribute constraints so queries combine keyword relevance with boolean filters.
* **HTTP route and auth layer:** `crates/meilisearch`, `crates/meilisearch-auth`, `routes`, and `routes-macros` guard endpoints via `master_key` except `GET /health`.
* **Offline maintenance and dumps:** `crates/meilitool`, `dump`, and `file-store` manage snapshots, migrations, and local object storage.
* **Workspace types and OpenAPI tools:** `Cargo.toml` (`edition = "2021"`) includes `meilisearch-types`, `openapi-generator`, `external-crates/async-openai`, and `tikv-jemallocator`.
* **Runtime TOML configuration:** `config.toml` sets `db_path = "./data.ms"`, `env = "development"`, `http_addr = "localhost:7700"`, and optional `master_key`.
* **Default opt-out telemetry:** `config.toml` enables analytics collection automatically unless an operator disables outbound telemetry explicitly.
* **Experimental embedder fault flag:** Release `v1.60.0` adds `ignoreEmbedderFailure` to ignore embedder errors when set to `true`.
* **Fuzzers and workload harnesses:** Repository verification uses `crates/fuzzers`, `BENCHMARKS.md`, `PROFILING.md`, and `workloads/` fixtures.
* **Split license and `heed` constraint:** Root `LICENSE` declares `MIT AND OpenLDAP AND BUSL-1.1` (`LICENSE-MIT`, `LICENSE-EE` `BSL-1.1`, `LICENSE-OPENLDAP` for `heed` `LMDB`).
* **Clean-room Sharbh search target:** Sharbh builds pure-Rust `MIT` search indexes with zero telemetry, fail-closed embedder checks, `srx-audit.db` receipts, and `cargo deny` gates (`ADR-0008`).
* **Why Sharbh disqualifies it:** `BUSL-1.1` (`LICENSE-EE`) and `OpenLDAP` (`heed`) violate `AGENTS.md` Section 1, so Sharbh excludes `meilisearch` and `milli` from code or runtime linkage.

```mermaid
flowchart LR
    Docs["Repo Docs + Code Symbols"] --> Index["Sharbh Clean-Room Index (MIT)"]
    Meili["meilisearch v1.60.2 (MIT + OpenLDAP + BSL-1.1)"] -.->|"Disqualified Boundary (No Linkage)"| Gate["AGENTS.md License Gate"]
    Gate --> Study["Public UX Patterns Only (Hybrid Search / Facets)"]
```

---

## Release Notes and Feature Evolution

* **`v1.60.2` (`2026-12-17`, pushed `2026-12-21`, `60,283` stars, `2,832` forks, `SPDX: MIT AND OpenLDAP AND BUSL-1.1`):** Ships a security fix with an upgrade recommendation for all users.
* **`v1.60.1` (`2026-12-10`):** Fixes ranking rule threshold to improve recall (`#6787`) and updates dependencies (`#6785`).
* **`v1.60.0` (`2026-12-07`):** Introduces runtime experimental flag `ignoreEmbedderFailure` (`#6764`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Default `config.toml`:** Sets `db_path = "./data.ms"`, `env = "development"`, `http_addr = "localhost:7700"`, and optional `master_key`.
* **Workspace crates (`Cargo.toml`):** `meilisearch`, `meilitool`, `meilisearch-types`, `meilisearch-auth`, `meili-snap`, `index-scheduler`, `dump`, `file-store`, `permissive-json-pointer`, `milli`, `filter-parser`, `fuzzers`, `tracing-trace`, `xtask`, `build-info`, `openapi-generator`, `http-client`, `routes-macros`, `routes`, and `external-crates/async-openai`.
* **Allocator choice:** Workspace dependencies include `tikv-jemallocator` (`0.7.0`).

---

## Developer Workflow Analysis

1. **Audit license files first:** Inspect root `LICENSE`, `LICENSE-MIT`, `LICENSE-EE`, and `LICENSE-OPENLDAP` before evaluating reuse.
2. **Observe public UX patterns:** Study typo tolerance, filter syntax, and instant-search latency expectations without copying code or schemas.
3. **Build clean-room `MIT` indexing:** Implement Sharbh's symbol, full-text, and vector search natively under `MIT`-compatible crates.
4. **Reject EE/BSL linkage:** Keep `meilisearch` and `milli` out of `Cargo.toml` dependency trees.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `60,283` stars, `2,832` forks, and `322` open issues on `meilisearch/meilisearch`, release `v1.60.2`.
* **Performance benchmarks:** Repo tracks `BENCHMARKS.md`, `PROFILING.md`, and `workloads/`; `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Security release cadence:** `v1.60.2` (`2026-12-17`) shipped an urgent security fix advising immediate upgrades.
* **Default telemetry opt-out:** `config.toml` documents built-in analytics collection enabled by default unless turned off.
* **Split-license legal ambiguity:** A green `MIT` README badge masks `BSL-1.1` (`LICENSE-EE`) production restrictions and `OpenLDAP` (`heed`) terms.
* **User pain points:** `322` open issues; `LMDB` disk amplification on large write workloads; `BSL-1.1` enterprise licensing friction for self-hosted production features.

---

## SWOT Analysis

* **Strengths:** Polished developer UX (`60,283` stars), Rust speed (`crates/milli`), hybrid keyword + vector search, fuzzers (`crates/fuzzers`), and fast release velocity (`v1.60.2`).
* **Weaknesses:** Split `MIT AND OpenLDAP AND BUSL-1.1` licensing blocks clean permissive reuse; telemetry is opt-out by default; LMDB storage footprint grows rapidly.
* **Opportunities:** Motivates Sharbh's clean-room `MIT` hybrid search experience inside `srx` with zero telemetry and strict license hygiene.
* **Threats:** Competing permissive search/vector databases (`tantivy`, `qdrant`, `lancedb`) avoid `BSL-1.1` production traps.

---

## Competitive Positioning and TCO

| Dimension | Meilisearch (`v1.60.2`) | Sharbh Clean-Room Search (`MIT`) |
| --- | --- | --- |
| Primary license | `MIT AND OpenLDAP AND BUSL-1.1` | Clean-room `MIT` core |
| Verdict in Sharbh | **`Disqualified`** | First-party `MIT` |
| Telemetry default | Enabled (opt-out in `config.toml`) | Zero telemetry, fail-closed |
| Rust edition | `2021` (`Cargo.toml`) | `2024` (`MSRV 1.92.0+`) |
| Production EE gate | Commercial license (`LICENSE-EE`) | Zero commercial feature walls |
| Execution model | Standalone HTTP daemon (`:7700`) | Embedded in-process library + daemon |

* **Operational TCO:** Avoiding `BSL-1.1` (`LICENSE-EE`) eliminates commercial license audits and dual-edition compliance overhead for Sharbh adopters.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legal compliance team:** Wants accurate SPDX identification (`MIT AND OpenLDAP AND BUSL-1.1`), not simplified README `MIT` badges.
* **Search engineer:** Wants typo-tolerant, faceted hybrid search latency benchmarks to guide clean-room Rust designs.
* **Privacy operator:** Wants local-first indexing with zero default outbound analytics beacons.
* **Switching costs:** High if locked into `LICENSE-EE` features; zero for Sharbh because Sharbh never links Meilisearch crates.

---

## STRIDE Threat Model

| Category | Risk in Meilisearch (`v1.60.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Missing `master_key` leaves `:7700` open in dev | Fail-closed auth on all Sharbh IPC |
| **Tampering** | `ignoreEmbedderFailure` silently drops index vectors | Surface indexing errors in receipts |
| **Repudiation** | Silent partial index updates hide stale results | Log index generation hash in `srx-audit.db` |
| **Information Disclosure** | Opt-out telemetry leaks instance metadata | Zero outbound telemetry by default |
| **Denial of Service** | Unbounded indexing queue spikes LMDB disk use | Cap queue memory and disk per worktree |
| **Elevation of Privilege** | Accidental `BSL-1.1` code copied into `MIT` repo | Enforce `Disqualified` license gate in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Engineer trusts green `MIT` README badge | `BSL-1.1` license breach | Critical | Root `LICENSE` audit | Check `LICENSE` + `LICENSE-EE` verbatim |
| `v1.60.2`-class security bug in daemon | API/data exposure | High | Advisory scan | Keep daemon out of Sharbh runtime |
| Default analytics left enabled | Unwanted metadata egress | Medium | Config audit | Enforce zero-telemetry defaults in `srx` |
| `ignoreEmbedderFailure = true` hides errors | Degraded hybrid recall | Medium | Recall test | Fail closed on embedder faults |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Web and app developers, search engineers, and SaaS teams seeking typo-tolerant faceted full-text and hybrid vector search via REST API. |
| **Positioning & Messaging** | Markets instant Rust-powered search (`crates/milli`, `v1.60.2`) with zero-config developer UX, while root `LICENSE` applies split `MIT AND OpenLDAP AND BUSL-1.1` terms. |
| **Distribution & Acquisition Channels** | Distributed via `meilisearch/meilisearch` (`60,283` stars, `2,832` forks, `v1.60.2`), `www.meilisearch.com`, Meilisearch Cloud SaaS, and client SDKs. |
| **Pricing, Packaging & Monetization** | Split open-core/commercial model: `MIT` core vs `BSL-1.1` (`LICENSE-EE`) requiring commercial licenses in production; Cloud pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Strong bottom-up PLG developer traction (`:7700` preview UI, green `MIT` README badge), converting production Enterprise Edition adopters to paid Cloud/EE licenses. |
| **Ecosystem, Partnerships & Moats** | Broad client SDK ecosystem, hybrid semantic/keyword ranking, and switching costs for apps built around `LICENSE-EE` features and LMDB indexes. |
| **Retention, Expansion & Risks** | `BSL-1.1` (`LICENSE-EE`) restrictions, `OpenLDAP` (`heed`) terms, opt-out telemetry defaults, `v1.60.2` security-fix urgency, and LMDB disk growth drive compliance churn. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target legal-sensitive engineering teams surprised to discover `BSL-1.1` (`LICENSE-EE`) and `OpenLDAP` terms behind Meilisearch's green `MIT` README badge, plus opt-out telemetry defaults.
* **Migration path to pure-Rust `MIT` Sharbh:** Disqualify Meilisearch from linkage under `AGENTS.md` and deliver clean-room hybrid symbol, full-text, and vector search inside Sharbh `MIT` crates with zero telemetry and fail-closed embedder errors (`ADR-0008`).
* **Auditability & governance counter-messaging:** Guarantee unambiguous `MIT` core compliance verified by `cargo deny` with zero dual-edition feature walls or `BSL-1.1` production audits.

---

## How Sharbh Surpasses or Uses This

### What Makes Meilisearch Effective Today

* Combines typo-tolerant full-text search, structured faceting, and hybrid vector ranking inside a fast Rust HTTP server (`60,283` stars, `v1.60.2`) with clean developer APIs and an async `index-scheduler`.

### How Sharbh Outperforms or Uses It

* **License-safe clean-room equivalent:** Sharbh disqualifies Meilisearch from code or runtime linkage (`MIT AND OpenLDAP AND BUSL-1.1`) and designs pure-Rust `MIT` indexing inspired only by observable instant-search UX.
* **Zero telemetry by default:** Ships local-first search without opt-out analytics collection.
* **Accurate license auditing:** Documents `LICENSE-EE` (`BSL-1.1`) and `LICENSE-OPENLDAP` verbatim despite README badge simplification.

### Structural Weaknesses Sharbh Refuses to Inherit

* Masking `BSL-1.1` commercial restrictions behind a green `MIT` README badge.
* Enabling outbound telemetry automatically unless operators disable it.
* Embedding `OpenLDAP` or `BSL-1.1` crates inside an `MIT`-licensed Rust workspace.

---

## Primary Sources

* [meilisearch/meilisearch Repository](https://github.com/meilisearch/meilisearch)
* [Meilisearch Root `LICENSE`](https://github.com/meilisearch/meilisearch/blob/main/LICENSE)
* [Meilisearch `LICENSE-EE` (`BSL-1.1`)](https://github.com/meilisearch/meilisearch/blob/main/LICENSE-EE)
* [Meilisearch `config.toml`](https://github.com/meilisearch/meilisearch/blob/main/config.toml)

---

## Cross-References

* [SurrealDB Dossier](../surrealdb/README.md)
* [Qdrant Dossier](../qdrant/README.md)
* [LanceDB Dossier](../lancedb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
