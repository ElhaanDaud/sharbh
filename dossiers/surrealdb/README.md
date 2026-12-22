# SurrealDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [surrealdb/surrealdb](https://github.com/surrealdb/surrealdb) *(`surrealdb.com`)*
* **Access & License:** Source-available, **Business Source License 1.1 (`BSL-1.1`)** — Database Service prohibition (`Change Date: 2030-01-01`, `Change License: Apache-2.0`)
* **Language / Stack:** **Rust** (`resolver = "3"`) multi-model document-graph database (`Cargo.toml`, `surrealdb/core`, `surrealdb/kvs-surrealkv`, `surrealdb/mcp`, `surrealdb/pgwire`, `surrealdb/mywire`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **SurrealDB** (`surrealdb/surrealdb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `surrealdb/surrealdb` | SPDX `NOASSERTION` | release `v4.0.2` | stars `33,479` | pushed `2026-12-06` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `surreal` server, SQL REPL, and embedded engine crates (`surrealdb/embedded`, `surrealdb/server`). |
| **TUI** | None | CLI shell and logs; no full-screen TUI. |
| **Desktop GUI** | Partial | Surrealist ecosystem exists separately; core repo is headless server/embedded Rust. |
| **IDE** | Partial | Ships `surrealdb/mcp` crate for Model Context Protocol agent access. |
| **Web** | Partial | Web-oriented realtime database API and RPC layer (`surrealdb/rpc`). |
| **Mobile** | None | No native mobile app in core repo. |
| **Tablet** | None | No native tablet app in core repo. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`BSL-1.1` Database Service ban:** Root `LICENSE` cites `SurrealDB 3.0` (`(c) 2025 SurrealDB Limited`) and prohibits offering it as a `"Database Service"` where third parties create, manage, or control schemas or tables.
* **Delayed Apache conversion:** `Change Date` in `LICENSE` is `2030-01-01`, when that covered release converts to `Apache License, Version 2.0`.
* **Built-in wire-protocol breadth:** Workspace includes `surrealdb/pgwire`, `surrealdb/pgsql`, `surrealdb/mywire`, `surrealdb/mysql`, `surrealdb/rpc`, `surrealdb/gql`, and `surrealdb/mcp`.
* **Rust resolver `3` workspace:** `Cargo.toml` uses Cargo `resolver = "3"` and tracks `size-probe` crates (`surrealdb/edge-size-probe`, `surrealdb/parser-next/size-probe`).

---

## Core Concepts and Technical Mechanisms

* **Multi-model unified engine:** Combines document, graph, relational SQL, and realtime subscriptions behind `surrealdb/core`, `surrealdb/datastore`, and `surrealdb/sqlplan`.
* **Pluggable key-value backends:** Separates execution from storage via `surrealdb/kvs`, `surrealdb/kvs-any`, `surrealdb/kvs-mem`, and `surrealdb/kvs-surrealkv`.
* **Integrated agent MCP surface:** Ships `surrealdb/mcp` inside the core workspace alongside `surrealdb/iam` and `surrealdb/observe`.
* **Embedded and server parity:** Exposes `surrealdb/embedded`, `surrealdb/engine-local`, `surrealdb/engine-api`, and `surrealdb/server` from one Rust monorepo.
* **Multi-protocol frontends:** Experiments with Postgres (`pgwire`), MySQL (`mywire`), and GraphQL (`gql`) protocol surfaces alongside its native query language.
* **Why Sharbh disqualifies it:** Under `AGENTS.md` Section 1, `BSL-1.1` is an explicitly excluded source-available license. Sharbh links zero SurrealDB crates and copies zero schemas or prompts, studying only public multi-model UX concepts cleanly.

```mermaid
flowchart LR
    Agent["Agent Memory / Graph Concept"] --> Clean["Sharbh Clean-Room Storage (MIT)"]
    Surreal["surrealdb v4.0.2 (BSL-1.1 until 2030)"] -.->|"Disqualified Boundary (No Linkage)"| Gate["AGENTS.md License Gate"]
    Gate --> Study["Public Multi-Model / MCP UX Only"]
```

---

## Release Notes and Feature Evolution

* **`v4.0.2` (`2026-12-04`, pushed `2026-12-06`, `33,479` stars, `1,432` forks, `BSL-1.1`):** Continues active Rust `resolver = "3"` release cadence while root `LICENSE` text still names `SurrealDB 3.0` (`Change Date: 2030-01-01`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace layout (`Cargo.toml`):** `resolver = "3"` workspace covering `surrealdb/cnf`, `surrealdb/catalog`, `surrealdb/core`, `surrealdb/datastore`, `surrealdb/embedded`, `surrealdb/engine-api`, `surrealdb/engine-local`, `surrealdb/expr`, `surrealdb/gql`, `surrealdb/iam`, `surrealdb/idx`, `surrealdb/kvs*`, `surrealdb/mcp`, `surrealdb/mysql`, `surrealdb/mywire`, `surrealdb/observe`, `surrealdb/parser-next`, `surrealdb/pgsql`, `surrealdb/pgwire`, `surrealdb/rpc`, `surrealdb/runtime`, `surrealdb/server`, and `surrealdb/sqlplan`.
* **Build and hygiene files:** Ships `deny.toml`, `flake.nix`, `fuzz/`, `SECURITY_GUIDE.md`, `CLAUDE.md`, `.cursor`, and `.gemini`.

---

## Developer Workflow Analysis

1. **Enforce license gate:** Reject `surrealdb` crates in `deny.toml` and `AGENTS.md` allowlist checks due to `BSL-1.1`.
2. **Study public concepts:** Review multi-model graph-plus-document ergonomics and `edge-size-probe` patterns from public docs without copying code.
3. **Use permissive alternatives:** Evaluate `turso` (`MIT`), `pglite` (`Apache-2.0`), or first-party `MIT` storage when building Sharbh features.
4. **Re-check after 2030:** Revisit individual archived snapshots only if they convert to `Apache-2.0` under the `LICENSE` change clause.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `33,479` stars, `1,432` forks, and `487` open issues on `surrealdb/surrealdb`, latest tag `v4.0.2`.
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness (excluded by license boundary).

---

## Security Posture, CVEs, and User Pain Points

* **`BSL-1.1` legal exposure:** Building multi-tenant or hosted schema-editing tools on top of SurrealDB risks violating the `"Database Service"` prohibition.
* **Complex multi-protocol attack surface:** Bundling `pgwire`, `mywire`, `gql`, `rpc`, and `mcp` inside one server expands parser and IAM exposure.
* **License-header lag:** Latest release tag is `v4.0.2` while root `LICENSE` header still cites `SurrealDB 3.0`, underscoring why versioned legal review matters.
* **User pain points:** `487` open issues; `BSL-1.1` blocks unrestricted commercial embedding; frequent major-version evolution (`3.0` -> `4.0`).

---

## SWOT Analysis

* **Strengths:** Ambitious pure-Rust multi-model engine (`33,479` stars, `resolver = "3"`), pluggable KVS (`kvs-surrealkv`), built-in `mcp`, `pgwire`/`mywire`, and `edge-size-probe` discipline.
* **Weaknesses:** `BSL-1.1` source-available restriction until `2030-01-01`; broad multi-protocol surface area; legal-text lag between `3.0` and `v4.0.2`.
* **Opportunities:** Validates demand for unified agent memory + graph + relational storage implemented cleanly under `MIT`.
* **Threats:** Permissive Rust databases (`turso`, `lancedb`, `qdrant`) avoid `BSL-1.1` compliance friction completely.

---

## Competitive Positioning and TCO

| Dimension | SurrealDB (`v4.0.2`) | Sharbh Clean-Room Storage (`MIT`) |
| --- | --- | --- |
| Primary license | `BSL-1.1` (until `2030-01-01`) | Clean-room `MIT` core |
| Verdict in Sharbh | **`Disqualified`** | First-party `MIT` |
| Rust resolver | `3` (`Cargo.toml`) | `3` (`Edition 2024`, `MSRV 1.92.0+`) |
| Multi-tenant restriction | Bans third-party Database Service | Zero commercial usage restriction |
| Protocol surface | `rpc` + `pgwire` + `mywire` + `gql` + `mcp` | Minimal scoped `MCP`/`ACP` + trait store |
| Audit posture | External binary (excluded) | Integrated `srx-audit.db` |

* **Operational TCO:** Eliminating `BSL-1.1` dependencies avoids commercial renegotiation and keeps Sharbh safe for commercial, SaaS, and enterprise deployments.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legal compliance team:** Wants unambiguous `MIT`/`Apache-2.0` dependency trees free from `BSL-1.1` `"Database Service"` clauses.
* **Database engineer:** Wants lessons from `kvs-surrealkv`, `edge-size-probe`, and unified graph-plus-SQL ergonomics without legal contamination.
* **Platform operator:** Wants predictable licensing across both self-hosted and multi-tenant enterprise agent deployments.
* **Switching costs:** High if deeply tied to SurrealDB's proprietary query syntax; zero for Sharbh because Sharbh never links SurrealDB.

---

## STRIDE Threat Model

| Category | Risk in SurrealDB (`v4.0.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Multi-protocol IAM drift across `pgwire`/`mywire`/`mcp` | Single policy engine across Sharbh IPC |
| **Tampering** | Unchecked `surrealdb/mcp` mutation tool | Fail-closed approvals on state writes |
| **Repudiation** | Ad-hoc graph mutations obscure lineage | Append-only signed receipts in `srx-audit.db` |
| **Information Disclosure** | Multi-tenant namespace isolation bug | Strict per-worktree isolation |
| **Denial of Service** | Complex graph/SQL query exhausts server RAM | Bounded queries inside `srx-sandbox` |
| **Elevation of Privilege** | Accidental `BSL-1.1` crate added to core | Hard `cargo deny` + `AGENTS.md` blocklist |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `BSL-1.1` crate enters Sharbh `Cargo.lock` | License violation | Critical | `cargo deny` CI check | Keep `Disqualified` blocklist enforced |
| Multi-tenant offering trips Database Service ban | Commercial liability | Critical | Legal review | Zero SurrealDB linkage in Sharbh |
| `LICENSE` lags behind major release `v4.0.2` | Scope uncertainty | High | Release license diff | Inspect root `LICENSE` on every audit |
| Unbounded protocol parser bug (`pgwire`/`gql`) | Server crash/exploit | High | Security advisories | Keep protocol surface minimal |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Application builders, AI/graph startups, and developers seeking a unified pure-Rust document, graph, relational SQL, and realtime database. |
| **Positioning & Messaging** | Markets an all-in-one Rust multi-model database (`resolver = "3"`, `v4.0.2`) bundling `surrealdb/mcp`, `pgwire`, `mywire`, `gql`, and embedded modes. |
| **Distribution & Acquisition Channels** | Distributed via `surrealdb/surrealdb` (`33,479` stars, `1,432` forks, `v4.0.2`), `surrealdb.com`, Surrealist desktop/web companion, and Rust crates. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` banning third-party `"Database Service"` until `2030-01-01` (`Apache-2.0` change date). Commercial Cloud pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via embedded/local Rust binary and SurrealQL ergonomics, monetized via commercial licensing and managed SurrealDB Cloud. |
| **Ecosystem, Partnerships & Moats** | Proprietary query language, pluggable `kvs-surrealkv`, and five wire protocols create strong lock-in once apps adopt SurrealDB schemas. |
| **Retention, Expansion & Risks** | `BSL-1.1` legal exposure on multi-tenant products, `LICENSE` header lag (`3.0` vs `v4.0.2`), `487` open issues, and broad protocol attack surface drive enterprise friction. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target SaaS, platform, and enterprise teams blocked from embedding SurrealDB by its `BSL-1.1` `"Database Service"` prohibition and delayed `2030-01-01` Apache conversion date.
* **Migration path to pure-Rust `MIT` Sharbh:** Enforce `Disqualified` status via `cargo deny`, keep zero SurrealDB linkage, and pair Sharbh `MIT` storage with permissive options (`turso` `MIT`, `pglite` `Apache-2.0`) behind first-party traits (`ADR-0008`).
* **Auditability & governance counter-messaging:** Ship clean `MIT` crates free of commercial multi-tenant restrictions and avoid embedding five overlapping database wire protocols inside the core ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes SurrealDB Effective Today

* Offers a modern pure-Rust (`resolver = "3"`) multi-model document, graph, and SQL database (`33,479` stars, `v4.0.2`) with pluggable KVS (`kvs-surrealkv`), built-in `surrealdb/mcp`, and multi-protocol wire frontends.

### How Sharbh Outperforms or Uses It

* **Permissive-only architecture:** Sharbh disqualifies SurrealDB (`BSL-1.1`) completely so every Sharbh crate stays clean `MIT` with zero commercial SaaS or multi-tenant restrictions.
* **Lean protocol boundary:** Avoids maintaining five overlapping database wire servers (`pgwire`, `mywire`, `gql`, `rpc`, `mcp`) inside the core ADE.
* **Binary size awareness:** Mirrors good engineering discipline like `edge-size-probe` inside Sharbh's own lean-binary checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* Adopting `BSL-1.1` dependencies with delayed `2030-01-01` Apache conversion dates.
* Restricting commercial or multi-tenant usage behind custom `"Database Service"` definitions.
* Bloating core ADE binaries with unused database wire-protocol stacks.

---

## Primary Sources

* [surrealdb/surrealdb Repository](https://github.com/surrealdb/surrealdb)
* [SurrealDB Root `LICENSE` (`BSL-1.1`)](https://github.com/surrealdb/surrealdb/blob/main/LICENSE)
* [SurrealDB `Cargo.toml`](https://github.com/surrealdb/surrealdb/blob/main/Cargo.toml)
* [SurrealDB Legal Information](https://surrealdb.com/legal)

---

## Cross-References

* [Meilisearch Dossier](../meilisearch/README.md)
* [Turso Dossier](../turso/README.md)
* [PGlite Dossier](../pglite/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
