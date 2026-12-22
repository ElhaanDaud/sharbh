# Convex Backend

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [convex/convex-backend](https://github.com/convex/convex-backend) *(transferred from `get-convex/convex-backend`; `docs.convex.dev`)*
* **Access & License:** Source-available, **Functional Source License 1.1 (`FSL-1.1-Apache-2.0`)** (`LICENSE.md`, `Copyright 2026 Convex, Inc.`)
* **Language / Stack:** **Rust** backend workspace + **TypeScript** client/runtime (`Cargo.toml`, `crates/`, `npm-packages/`, `self-hosted/`, `Justfile`, `mise.toml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Convex Backend** (`convex/convex-backend`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `convex/convex-backend` | SPDX `NOASSERTION` | release `precompiled-2026-12-21-26984c6` | stars `12,871` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust backend server binary (`self-hosted/`, daily `precompiled-*` releases) plus `npm-packages/` CLI tooling. |
| **TUI** | None | Headless reactive database and function server. |
| **Desktop GUI** | None | No native desktop GUI in backend repo. |
| **IDE** | Partial | Ships `crates/AGENTS.md` and TypeScript codegen conventions for AI-assisted app building. |
| **Web** | Full | Designed for reactive live-updating web apps and TypeScript server functions. |
| **Mobile** | Partial | Client libraries support web/mobile JS ecosystems outside core Rust server. |
| **Tablet** | Partial | Client SDK integration only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`FSL-1.1-Apache-2.0` Competing Use ban:** `LICENSE.md` (`Copyright 2026 Convex, Inc.`) prohibits any `"Competing Use"` — offering a commercial product or service that substitutes for Convex or provides substantially similar functionality — before future conversion to `Apache-2.0`.
* **Transfer lineage:** Formerly hosted at `get-convex/convex-backend` (live GitHub transfer redirects to `convex/convex-backend`).
* **Daily precompiled releases:** Ships rolling tags like `precompiled-2026-12-22-756d354`, `precompiled-2026-12-22-34967a8`, and `precompiled-2026-12-21-26984c6`.
* **Embedded JS isolate runtime:** Workspace includes `crates/isolate`, `crates/function_runner`, `crates/node_executor`, `crates/js_build`, and `crates/ai_gateway_jwt`.

---

## Core Concepts and Technical Mechanisms

* **Reactive strongly consistent database:** `crates/database`, `crates/model`, `crates/indexing`, and `crates/pb_data_sync` power transactional TypeScript server functions with live client subscriptions.
* **Large Rust workspace (`Cargo.toml`):** Uses Cargo `resolver = "2"` across `crates/*` (`application`, `authentication`, `aws_s3`, `backend_harness`, `clusters`, `database`, `db_connection`, `exports`, `file_storage`, `function_runner`, `isolate`, `keybroker`, `load_generator`, `local_backend`, `migrations_model`, `node_executor`, `pb_extras`).
* **TLS and crypto baseline:** `Cargo.toml` depends on `aws-lc-rs` (`1.18.1`) with `rustls` rather than OpenSSL inside `aws-config`.
* **Built-in randomized test harness:** README notes randomized testing and dedicated crates (`crates/backend_harness`, `crates/load_generator`) synced closely from internal development.
* **Dual toolchain configs:** Root ships `Justfile`, `mise.toml`, `mise.lock`, `dprint.json`, `.nvmrc`, `.nvmrc.22`, `.nvmrc.26`, `rust-toolchain`, and `BUILD.md`.
* **Why Sharbh disqualifies it:** Under `AGENTS.md` Section 1, `FSL-1.1-Apache-2.0` is an explicitly excluded source-available license. Sharbh copies zero Convex backend code, crates, or schemas, and keeps its core strictly `MIT` with zero Competing Use restrictions.

```mermaid
flowchart LR
    WebApp["Reactive App Concept (Live Queries)"] --> Clean["Sharbh Clean-Room Design (MIT)"]
    Cvx["convex-backend (FSL-1.1-Apache-2.0)"] -.->|"Disqualified Boundary (No Linkage)"| Gate["AGENTS.md License Gate"]
    Gate --> Study["Public Reactive UX Only"]
```

---

## Release Notes and Feature Evolution

* **`precompiled-2026-12-22-756d354` (`2026-12-22`, `12,870` stars, `878` forks, `FSL-1.1-Apache-2.0`):** Daily rolling precompiled backend build synced from internal Convex development.
* **`precompiled-2026-12-22-34967a8` (`2026-12-22`):** Same-day precompiled backend artifact.
* **`precompiled-2026-12-21-26984c6` (`2026-12-21`):** Prior daily precompiled backend build.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace layout (`Cargo.toml`):** `members = ["crates/*", "crates/convex/sync_types"]`, `exclude = ["crates/py_client", "crates/python_client_tests"]`, `resolver = "2"`.
* **Core dependencies:** `ada-url`, `ahash`, `arc-swap`, `async-broadcast`, `async-channel`, `async_zip`, `aws-config`, `aws-lc-rs`, and `aws-sdk-firehose`.
* **Self-hosting directory:** `self-hosted/` holds deployment artifacts alongside `demo/` and `npm-packages/`.

---

## Developer Workflow Analysis

1. **Inspect `LICENSE.md` first:** Confirm `FSL-1.1-Apache-2.0` terms before referencing any crate or workspace pattern.
2. **Block Cargo inclusion:** Exclude `convex-backend` crates from Sharbh `Cargo.toml` and `deny.toml` allowlists.
3. **Study public concepts cleanly:** Observe reactive query ergonomics and deterministic simulation testing concepts without copying code.
4. **Use permissive alternatives:** Evaluate `pglite` (`Apache-2.0`), `turso` (`MIT`), or `libsql` (`MIT`) when building or testing permissive backends.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,870` stars, `878` forks, and `314` open issues on `convex/convex-backend`, daily `precompiled-*` release cadence.
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness (excluded by `FSL-1.1-Apache-2.0` license boundary).

---

## Security Posture, CVEs, and User Pain Points

* **`FSL-1.1` legal boundary:** Broad `"Competing Use"` wording restricts commercial SaaS products offering substantially similar reactive backend functionality.
* **Multi-runtime execution surface:** Bundling `crates/isolate`, `crates/node_executor`, and `crates/function_runner` expands sandbox isolation requirements for untrusted server functions.
* **Daily un-SemVered builds:** Rolling `precompiled-YYYY-MM-DD-<sha>` tags lack conventional SemVer stability notes in GitHub release bodies.
* **User pain points:** `314` open issues; `FSL-1.1-Apache-2.0` licensing uncertainty for commercial integrators; empty release-note descriptions on precompiled tags.

---

## SWOT Analysis

* **Strengths:** Polished LLM-friendly reactive database ergonomics (`12,870` stars), strong Rust core (`aws-lc-rs`, `rustls`), randomized testing (`backend_harness`), and daily build syncs.
* **Weaknesses:** `FSL-1.1-Apache-2.0` source-available restriction; empty release notes on `precompiled-*` tags; heavy dual Rust + Node/isolate build matrix.
* **Opportunities:** Validates demand for strongly consistent, reactive local-first state APIs implemented cleanly under `MIT`.
* **Threats:** Permissive alternatives (`electric-sql/pglite`, `tursodatabase/turso`, `tursodatabase/libsql`) remove commercial Competing Use friction entirely.

---

## Competitive Positioning and TCO

| Dimension | Convex Backend (`FSL-1.1`) | Sharbh Clean-Room Storage (`MIT`) |
| --- | --- | --- |
| Primary license | `FSL-1.1-Apache-2.0` | Clean-room `MIT` core |
| Verdict in Sharbh | **`Disqualified`** | First-party `MIT` |
| Release scheme | Daily `precompiled-YYYY-MM-DD-<sha>` | Strict SemVer (`VERSION`) |
| Commercial SaaS ban | Prohibits `"Competing Use"` | Zero commercial restriction |
| Function runtime | `crates/isolate` + `node_executor` | Pure-Rust + WASI `0.3` sandbox |
| Permissive alternatives | N/A | `pglite` / `turso` / `libsql` `Interop` |

* **Operational TCO:** Rejecting `FSL-1.1-Apache-2.0` removes ongoing legal review around whether new agent backend features trigger `"Competing Use"` clauses.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legal compliance team:** Wants strict `MIT`/`Apache-2.0` dependencies free from `FSL-1.1` `"Competing Use"` clauses.
* **Backend engineer:** Wants reactive query invalidation and randomized test-harness concepts without copying restricted code.
* **Release operator:** Wants SemVer tags and readable changelogs rather than empty `precompiled-*` releases.
* **Switching costs:** High for apps built on Convex server functions; zero for Sharbh because Sharbh excludes `convex-backend`.

---

## STRIDE Threat Model

| Category | Risk in Convex Backend (`FSL-1.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured `keybroker` or `ai_gateway_jwt` token | Single fail-closed Sharbh auth broker |
| **Tampering** | Untrusted JS function escapes `crates/isolate` | Run untrusted extensions in WASI `0.3` |
| **Repudiation** | Un-SemVered rolling tag obscures deployed code | Pin exact SemVer + commit receipts |
| **Information Disclosure** | Cross-tenant read in reactive subscription cache | Strict per-worktree isolation |
| **Denial of Service** | Runaway `node_executor` task exhausts server RAM | Enforce hard sandbox CPU/memory caps |
| **Elevation of Privilege** | Accidental `FSL-1.1` crate linked into `MIT` core | Enforce `Disqualified` blocklist in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `FSL-1.1` crate copied into Sharbh | License breach | Critical | `cargo deny` + license scan | Block `convex-backend` completely |
| Commercial feature triggers Competing Use | Legal dispute | Critical | Legal review | Zero runtime or source coupling |
| Rolling `precompiled-*` tag regresses | Silent prod break | Medium | Changelog audit | Require SemVer releases for `Interop` |
| `node_executor` + `isolate` drift | Inconsistent behavior | Low | Test suite | Keep single pure-Rust/WASI runtime |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack TypeScript developers, startups, and LLM-assisted app builders seeking a strongly consistent reactive database with server functions and live queries. |
| **Positioning & Messaging** | Markets pure TypeScript backend simplicity for humans and LLMs (`docs.convex.dev`) backed by a Rust workspace (`crates/*`), under `FSL-1.1-Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `convex/convex-backend` (`12,870` stars, `878` forks), daily `precompiled-*` GitHub releases, `npm-packages/`, and `self-hosted/` artifacts. |
| **Pricing, Packaging & Monetization** | Source-available `FSL-1.1-Apache-2.0` (`LICENSE.md`) self-hosted backend alongside managed Convex Cloud; commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led PLG funnel attracting web builders with live-updating queries and LLM-friendly docs, converting production teams into managed hosting. |
| **Ecosystem, Partnerships & Moats** | Deep coupling between TypeScript server functions, reactive client libraries, `crates/isolate`, `crates/node_executor`, and internal daily build syncs. |
| **Retention, Expansion & Risks** | Broad `FSL-1.1` `"Competing Use"` wording, un-SemVered rolling `precompiled-*` tags, and dual Rust/JS runtime complexity drive commercial compliance caution. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target platform and legal teams that refuse `FSL-1.1-Apache-2.0` `"Competing Use"` restrictions inside commercial or multi-tenant developer tools.
* **Migration path to pure-Rust `MIT` Sharbh:** Disqualify `convex-backend` from linkage under `AGENTS.md`, keep Sharbh strictly `MIT`, and point app builders toward permissive backends (`pglite`, `turso`, `libsql`).
* **Auditability & governance counter-messaging:** Ship explicit SemVer releases (`VERSION`) and WASI `0.3` extension isolation rather than rolling `precompiled-*` tags and mixed JS isolate runtimes.

---

## How Sharbh Surpasses or Uses This

### What Makes Convex Backend Effective Today

* Offers a strongly consistent, reactive database and TypeScript function platform (`12,870` stars) built on a well-tested Rust workspace (`aws-lc-rs`, `rustls`, randomized `backend_harness`) synced daily from internal development.

### How Sharbh Outperforms or Uses It

* **Unrestricted `MIT` posture:** Sharbh disqualifies `convex-backend` (`FSL-1.1-Apache-2.0`) so Sharbh stays 100% free of `"Competing Use"` constraints.
* **Clear SemVer discipline:** Ships explicit SemVer checkpoints and changelogs rather than undocumented daily `precompiled-*` builds.
* **Clean WASI sandboxing:** Runs untrusted user extensions in WASI `0.3` rather than mixing embedded JS isolates and `node_executor`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Adopting `FSL-1.1-Apache-2.0` source-available dependencies with ambiguous `"Competing Use"` terms.
* Publishing rolling `precompiled-*` releases with empty changelogs.
* Coupling core ADE storage to a hosted TypeScript reactive backend.

---

## Primary Sources

* [convex/convex-backend Repository](https://github.com/convex/convex-backend)
* [Convex `LICENSE.md` (`FSL-1.1-Apache-2.0`)](https://github.com/convex/convex-backend/blob/main/LICENSE.md)
* [Convex Official Documentation](https://docs.convex.dev)
* [Convex `Cargo.toml`](https://github.com/convex/convex-backend/blob/main/Cargo.toml)

---

## Cross-References

* [Convex Chef Dossier](../convex-chef/README.md)
* [Turso Dossier](../turso/README.md)
* [PGlite Dossier](../pglite/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
