# PGlite

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [electric-sql/pglite](https://github.com/electric-sql/pglite) *(`pglite.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (bundled Postgres under `POSTGRES-LICENSE`)
* **Language / Stack:** **TypeScript / WebAssembly** embeddable PostgreSQL build (`packages/pglite`, `packages/pglite-socket`, `packages/pglite-sync`, `packages/pglite-tools`, `packages/pglite-extensions`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **PGlite** (`electric-sql/pglite`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `electric-sql/pglite` | SPDX `Apache-2.0` | release `@electric-sql/pglite-plpgsql-check@0.1.0` | stars `16,476` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `packages/pglite-tools` (`pg_dump`), `packages/pglite-repl`, and `packages/pglite-socket`. |
| **TUI** | None | No full-screen TUI client. |
| **Desktop GUI** | None | Embeds into webviews, Node.js, or Bun apps. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Full | Primary target: WASM Postgres in browser (`3.7mb` gzipped), React (`pglite-react`), and Vue (`pglite-vue`). |
| **Mobile** | Partial | Runs inside browser/webview JS engines; no native Swift/Kotlin SDK. |
| **Tablet** | Partial | Browser/webview execution only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Monorepo package suite:** `packages/` ships `pglite`, `pg-protocol`, `pglite-age`, `pglite-extensions`, `pglite-icu-full`, `pglite-prepopulatedfs`, `pglite-react`, `pglite-repl`, `pglite-socket`, `pglite-sync`, `pglite-tools`, `pglite-utils`, `pglite-vue`, and `psql-websockets`.
* **Postgres 19.0 WASM target:** Release `@electric-sql/pglite@0.6.0` (`2026-11-23`) upgrades the embedded engine to PostgreSQL `19.0`, while `packages/pglite/package.json` tracks `0.6.4`.
* **Extension loading:** Includes `pglite-pgvector` (`0.1.0`), `pglite-age`, `pglite-plpgsql-check` (`0.1.0`), and `pglite-icu-full`.
* **Local tool binaries:** Root `package.json` builds WASM builds of `initdb`, `pg_dump`, and `psql` (`wasm:copy-initdb`, `wasm:copy-pgdump`, `wasm:copy-psql`).

---

## Core Concepts and Technical Mechanisms

* **Compact single-user WASM Postgres:** Compiles PostgreSQL into a `3.7mb` gzipped WebAssembly module packaged as `@electric-sql/pglite` for browser, Node.js (`>=20`), and Bun runtimes.
* **Zero-daemon embedded storage:** Replaces external Postgres server processes with an in-process instance backed by browser or local filesystem state (`pglite-prepopulatedfs`).
* **Wire-protocol compatibility:** `packages/pg-protocol` and `packages/pglite-socket` expose Postgres wire framing so existing SQL clients can attach locally.
* **Reactive UI bindings:** `packages/pglite-react`, `packages/pglite-vue`, and `packages/pglite-sync` connect live query subscriptions to local-first frontend frameworks.
* **Dual license clarity:** Root `LICENSE` is `Apache-2.0`, while the bundled PostgreSQL engine ships with `POSTGRES-LICENSE` (BSD-style permissive terms).
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust local storage for its own state (`srx-audit.db`), and treats `pglite` as an optional `Interop` target when agents test Postgres migrations or web apps locally without launching a container daemon.

```mermaid
flowchart LR
    App["Target TS / Web App"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| PgLite["@electric-sql/pglite 0.6.x (WASM)"]
    PgLite --> Pg19["PostgreSQL 19.0 Core"]
    PgLite --> Ext["pgvector / age / pglite-socket"]
```

---

## Release Notes and Feature Evolution

* **`@electric-sql/pglite@0.6.0` (`2026-11-23`, `packages/pglite/package.json` at `0.6.4`, `16,476` stars, `505` forks, `Apache-2.0`):** Upgrades embedded engine to PostgreSQL `19.0`.
* **`@electric-sql/pglite-vue@0.5.0` (`2026-11-23`):** Updates dependencies to `@electric-sql/pglite@0.6.0` and `@electric-sql/pglite-pgvector@0.1.0`.
* **`@electric-sql/pglite-tools@0.5.0` (`2026-11-23`):** Aligns WASM `pg_dump` tooling with `@electric-sql/pglite@0.6.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package entrypoints (`packages/pglite/package.json`):** Exports `.`, `./template`, and ESM/CJS bundles (`dist/index.js`, `dist/index.cjs`, `dist/index.d.ts`).
* **Workspace build scripts (`package.json`):** Requires `node >=20` and `pnpm >=9`; provides `ts:build`, `ts:build:debug`, `ci:version`, `wasm:copy-pglite`, `wasm:copy-pglite-extensions`, `wasm:copy-initdb`, `wasm:copy-pgdump`, and `wasm:copy-psql`.
* **License metadata:** `LICENSE` (`Apache-2.0`) plus `POSTGRES-LICENSE` (`Copyright (c) 1996-2021, PostgreSQL Global Development Group`).

---

## Developer Workflow Analysis

1. **Install package:** Engineer adds `@electric-sql/pglite` (plus optional `pglite-sync`, `pglite-react`, or `pglite-pgvector`) via `pnpm` or `npm`.
2. **Boot in-process DB:** Application or test harness opens an ephemeral or persisted WASM Postgres instance with zero daemon setup.
3. **Verify migrations:** Sharbh agent runs schema migrations and SQL tests inside Node.js/Bun via `srx-sandbox`.
4. **Inspect or dump:** Operator attaches via `pglite-socket` or exports SQL via `pglite-tools` (`pg_dump`).

---

## Empirical Metrics and Benchmarks

* **Bundle size claim:** `3.7mb` gzipped in `packages/pglite/package.json`; `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `16,476` stars, `505` forks, and `205` open issues on `electric-sql/pglite` (`Apache-2.0`), README notes `alpha` status.

---

## Security Posture, CVEs, and User Pain Points

* **Alpha maturity caveat:** Upstream README explicitly tags PGlite status as `alpha`, so production durability guarantees differ from managed Postgres servers.
* **Socket exposure:** Enabling `packages/pglite-socket` binds a local TCP/socket listener; untrusted workspaces should keep it scoped to loopback only.
* **Extension supply chain:** Pre-built WASM extensions (`pglite-extensions`, `pglite-age`, `pglite-plpgsql-check`) carry their own build provenance and PostgreSQL `19.0` ABI compatibility requirements.
* **User pain points:** `205` open issues; single-user WASM concurrency limits; Node.js/JS runtime required rather than a native Rust library crate.

---

## SWOT Analysis

* **Strengths:** Tiny `3.7mb` gzipped Postgres `19.0` WASM build (`16,476` stars, `Apache-2.0`), zero daemon setup, rich extension suite (`pgvector`, `age`, `icu-full`), and `pglite-socket` wire compatibility.
* **Weaknesses:** Still labeled `alpha` upstream, single-connection WASM execution model, and JS/TS runtime coupling.
* **Opportunities:** Gives Sharbh fast, ephemeral Postgres migration testing inside `srx-sandbox` without booting Docker or `finch`.
* **Threats:** Native embedded Rust databases (`turso`, SQLite) run faster with smaller memory footprints when Postgres dialect parity is unnecessary.

---

## Competitive Positioning and TCO

| Dimension | PGlite (`0.6.x`) | Sharbh Local Storage + `Interop` |
| --- | --- | --- |
| Primary license | `Apache-2.0` + `POSTGRES-LICENSE` | Clean-room `MIT` core |
| Runtime | TypeScript / WASM (`Node >=20`, Browser, Bun) | Pure Rust core; optional WASM/JS `Interop` |
| SQL dialect | PostgreSQL `19.0` | Native core store + optional Postgres target |
| Bundle footprint | `3.7mb` gzipped (upstream claim) | Zero JS runtime in core binary |
| Multi-user server | Single-user embedded (`pglite-socket` bridge) | Daemon-brokered local state |
| Maturity | Upstream `alpha` | Spec and progressive rollout |

* **Operational TCO:** Eliminates local Postgres Docker containers for frontend and migration test suites while keeping Sharbh's core binary free of Node.js or PostgreSQL C/WASM toolchains.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack engineer:** Wants real PostgreSQL `19.0` SQL and `pgvector` queries inside browser previews and unit tests with zero Docker install.
* **Database team:** Wants fast CI migration dry-runs via `pglite-tools` (`pg_dump`) and `pglite-plpgsql-check`.
* **Test operator:** Wants ephemeral, deterministic database instances per test file without port collisions.
* **Switching costs:** Low; standard PostgreSQL SQL and `pg-protocol` let apps move cleanly to hosted or containerized Postgres later.

---

## STRIDE Threat Model

| Category | Risk in PGlite (`0.6.x`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Local `pglite-socket` accepts unauthenticated clients | Bind socket to loopback or ephemeral path in `srx-sandbox` |
| **Tampering** | Malicious SQL script modifies persisted FS snapshot | Run migration tests on disposable CoW worktree copies |
| **Repudiation** | Ephemeral WASM test run leaves no schema diff log | Record migration exit status and SQL checksum in `srx-audit.db` |
| **Information Disclosure** | Prepopulated FS image embeds sample secrets | Scan `pglite-prepopulatedfs` fixtures before bundling |
| **Denial of Service** | Unbounded SQL query stalls Node/WASM thread | Enforce execution timeouts inside `srx-sandbox` |
| **Elevation of Privilege** | Unsafe npm postinstall or untrusted extension `.wasm` | Run `pnpm` with lockfile pinning and isolated FS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Postgres `19.0` extension ABI mismatch | Load crash in test suite | Medium | Extension init error | Pin `@electric-sql/pglite` and extensions together |
| Alpha bug corrupts local DB directory | Lost local dev state | Medium | Startup recovery failure | Treat PGlite DBs as disposable test artifacts |
| Single-user lock blocks parallel tests | Flaky CI runs | Low | Connection busy error | Allocate one instance per worker process |
| `pglite-socket` left bound on shared host | Local port exposure | Low | Socket check | Restrict bindings to loopback ephemeral ports |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack web engineers, database teams, and test authors running PostgreSQL `19.0` inside browsers, Node.js (`>=20`), or Bun without Docker. |
| **Positioning & Messaging** | Markets a `3.7mb` gzipped WASM PostgreSQL build with zero daemon setup, `pgvector`, React/Vue hooks, and wire-compatible `pglite-socket`. |
| **Distribution & Acquisition Channels** | Distributed via `electric-sql/pglite` (`16,476` stars, `505` forks, `0.6.x`), npm/pnpm `@electric-sql/pglite` suite, and `pglite.dev`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` + `POSTGRES-LICENSE` packages (`$0`). ElectricSQL commercial sync/cloud pricing and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve bottom-up PLG adoption via `pnpm add @electric-sql/pglite`, expanding into `pglite-sync`, `pglite-react`, and ElectricSQL local-first stacks. |
| **Ecosystem, Partnerships & Moats** | Deep PostgreSQL `19.0` compatibility (`pg_dump`, `initdb`, `psql`, `pgvector`, `pglite-age`) plus reactive frontend framework adapters. |
| **Retention, Expansion & Risks** | Upstream `alpha` status, single-user WASM concurrency limits, JS/TS runtime coupling, and `205` open issues limit core production durability. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Use `@electric-sql/pglite` strictly as an optional Postgres test `Interop` target inside `srx-sandbox` for zero-Docker migration dry-runs.
* **Zero-lock-in land-and-expand path:** Run target repo PGlite tests on disposable CoW worktrees with receipt tracking in `srx-audit.db` while keeping Sharbh metadata in pure-Rust storage under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Never embed Node.js or `alpha`-status WASM Postgres inside Sharbh's core binary, and keep `pglite-socket` restricted to loopback ephemeral paths.

---

## How Sharbh Surpasses or Uses This

### What Makes PGlite Effective Today

* Delivers genuine PostgreSQL `19.0` inside a `3.7mb` gzipped WebAssembly package (`16,476` stars, `Apache-2.0` + `POSTGRES-LICENSE`) with reactive React/Vue bindings, `pglite-socket`, `pgvector`, and zero external daemon requirements.

### How Sharbh Outperforms or Uses It

* **Optional Postgres test `Interop`:** Lets agents run Postgres migration checks inside `srx-sandbox` without installing Docker or starting a persistent server.
* **Pure-Rust core storage:** Sharbh refuses to embed a `Node.js` runtime or WASM Postgres engine for its own metadata and audit logs.
* **Ephemeral CoW isolation:** Executes target repo PGlite tests inside disposable worktrees with recorded receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on `alpha`-status WASM single-user storage for critical IDE state.
* Pulling a TypeScript/Node.js runtime dependency into a pure-Rust ADE core.
* Leaving unauthenticated `pglite-socket` listeners open across workspaces.

---

## Primary Sources

* [electric-sql/pglite Repository (Apache-2.0)](https://github.com/electric-sql/pglite)
* [PGlite Official Website](https://pglite.dev)
* [PGlite `POSTGRES-LICENSE`](https://github.com/electric-sql/pglite/blob/main/POSTGRES-LICENSE)
* [`packages/pglite/package.json`](https://github.com/electric-sql/pglite/blob/main/packages/pglite/package.json)

---

## Cross-References

* [Turso Dossier](../turso/README.md)
* [Meilisearch Dossier](../meilisearch/README.md)
* [SurrealDB Dossier](../surrealdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
