# SeaORM

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [SeaQL/sea-orm](https://github.com/SeaQL/sea-orm)
* **Access & License:** **`MIT OR Apache-2.0`** (`SeaQL/sea-orm`; GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** Async **Rust** ORM (**Edition 2024**) layered over **`sea-query` 1.0**, **`sqlx` 0.9**, and **`tokio`**, plus `sea-orm-cli`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SeaORM**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SeaQL/sea-orm` | SPDX `Apache-2.0` | release `2.0.4` | stars `10,045` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SeaORM `2.0` is an async, runtime-database-agnostic Rust ORM built on `sea-query` `1.0` and `sqlx` `0.9` supporting PostgreSQL, MySQL, MariaDB, and SQLite with Rust-native migrations and dense entity definitions.

* **Dense entity format (`2.0`):** Declares relations directly on model structs using attributes (`#[sea_orm(has_one)]`, `#[sea_orm(has_many)]`), eliminating verbose 1.0 boilerplate enums.
* **Path-based relation loading:** Fetches nested parent-child graphs cleanly via `.with()` loaders instead of manual N+1 join assembly.
* **Dedicated `InsertMany` API:** Decouples bulk inserts from `insert_one`, returning `Option<Value>` for `last_insert_id` and handling empty iterators safely without panics.
* **Rust 2024 & `tokio` baseline:** Upgrades to Rust `Edition 2024`, drops deprecated `async-std` in favor of `tokio`, and enables SQLite `RETURNING` clauses by default.
* **Layered `sea-query` `1.0` core:** Exposes typed AST builders requiring explicit `ExprTrait` imports for methods such as `.eq()` and `.like()`, allowing clean drop-downs to raw SQL.
* **`sqlx` `0.9` driver foundation:** Inherits async connection pooling, TLS backends, and parameterized queries; exposes `.map_sqlx_postgres_pool_opts()` on `ConnectOptions`.
* **Runtime database agnosticism:** Targets SQLite, PostgreSQL, MySQL, and MariaDB through one entity crate configured dynamically at startup.
* **Cross-database Rust migrations:** Authors DDL inside Rust crates using `sea-query` builders (`sea-orm-migration`) rather than dialect-locked SQL scripts.
* **`sea-orm-cli` generator:** Scaffolds entities from live schemas with `--entity-format dense` and concise `#[sea_orm(column_name = "...")]` attributes inside `DeriveColumn`.
* **Mock & test database backend:** Ships a built-in `MockDatabase` trait adapter for unit testing query logic without spinning up live SQL servers.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Companion (`sea-orm-cli`) | Generates entities (`--entity-format dense`) and drives migrations. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Indirect (`rust-analyzer`) | Relies on Rust proc-macros and standard `cargo` diagnostics. |
| Web | Not shipped | Library crate only; pairs with Axum/Actix/Poem web servers. |
| Mobile | Not shipped | No mobile app. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI flags:** `sea-orm-cli generate entity --entity-format dense` emits compact `2.0` entities; `sea-orm-cli migrate up/down/status` runs Rust migrations.
* **Environment variables:** Reads `DATABASE_URL` by default inside CLI commands and migration runners.
* **Feature flags:** Switches backends (`sqlx-sqlite`, `sqlx-postgres`, `sqlx-mysql`), runtimes (`runtime-tokio-rustls`), and `mock` test helpers.

---

## Architecture

```mermaid
flowchart LR
    App["Target Rust Service / Entity Crate"] --> ORM["SeaORM 2.0 (Dense Entities / .with() / InsertMany)"]
    ORM --> Query["sea-query 1.0 (Typed SQL AST / ExprTrait)"]
    ORM --> Pool["sqlx 0.9 Pool (tokio + rustls)"]
    Pool --> DB["SQLite (RETURNING) / Postgres / MySQL / MariaDB"]
    CLI["sea-orm-cli (--entity-format dense)"] --> App
```

---

## Release Notes and Feature Evolution

* **`2.0.4` (verified `2026-12-15`, `10,044` stars):** Upgrades `SeaQL/sea-orm` (`MIT OR Apache-2.0`) to Rust `Edition 2024`, `sea-query 1.0`, `sqlx 0.9`, and `tokio` (dropping `async-std`).
* **Dense entity format (`2.0`):** Declares `has_one` and `has_many` relations directly on model structs with `.with()` path-based loading.
* **Dedicated `InsertMany` API:** Returns `Option<Value>` for `last_insert_id` and handles empty iterators cleanly without panicking.
* **SQLite `RETURNING` & `MockDatabase`:** Enables SQLite `RETURNING` by default and provides mock query adapters for DB-free unit tests.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `sea-orm-cli generate entity --entity-format dense` | CLI | Emits compact `2.0` relation attributes | Used when targeting SeaORM repos |
| `sea-orm-cli migrate up/down/status` | CLI | Runs Rust-authored `sea-orm-migration` DDL | Previewed on ephemeral `DbBranchProvider` DB |
| `DATABASE_URL` | Environment | Target DB for CLI generation and migrations | Isolated per worktree; no prod creds |
| `sqlx-*` & `runtime-tokio-rustls` | Cargo feature | Picks backend and pure-Rust TLS | Keeps `openssl-sys` off workspace |
| `mock` feature (`MockDatabase`) | Test feature | Runs unit tests without live SQL server | Fast agent feedback loop in CI |

---

## Developer Workflow Analysis

1. **Multi-DB entity modeling:** Teams model `SQLite`, `PostgreSQL`, `MySQL`, and `MariaDB` schemas once using `2.0` dense entities and `.with()` loaders.
2. **DB-free unit tests:** Agents run fast query logic checks against `MockDatabase` inside sandboxes with zero SQL containers.
3. **Ephemeral migration preview:** Before proposing DDL changes, agents run `sea-orm-migration` against ephemeral SQLite or `DbBranchProvider` databases.
4. **Slim daemon boundary:** Sharbh's own internal SQLite stores stay on plain parameterized SQL so `srxd` avoids ORM proc-macro compile bloat.

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `2.0.4` carries `10,044` GitHub stars with active commits pushed `2026-12-15`.
* **Measured runtime benchmarks:** SeaORM `2.0` publishes ergonomic upgrades without an official Sharbh inner-loop query-latency benchmark (`unmeasured` overhead vs. compile-time `sqlx::query!` inside `srxd`).
* **Edition alignment:** Matches Sharbh's Rust `Edition 2024` baseline and `tokio` async runtime directly.

---

## Architectural Trade-offs, Security & User Pain Points

* **Opaque Rust-authored DDL:** Writing migrations in Rust prevents static SQL linters, non-Rust agents, and human reviewers from auditing exact DDL diffs without compiling and running the crate.
* **Proc-macro compile cost:** Heavy derive macros and generic `sea-query` bounds inflate incremental build times if pulled into core daemon crates (`srxd`).
* **Runtime vs. compile-time checking:** Dynamic builders shift certain column/type mismatches from compile time to runtime compared to `sqlx::query!` or Diesel.
* **2.0 migration friction:** Moving from 1.x requires explicit `ExprTrait` imports, replacing `DeriveCustomColumn`, and adopting the new `InsertMany` return contract.
* **Workspace-target boundary:** Unnecessary for Sharbh's own single-engine SQLite metadata stores where plain parameterized SQL keeps diffs crystal clear.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Edition 2024` + `tokio` + `sqlx 0.9` alignment (`2.0.4`, `10,044` stars, `MIT OR Apache-2.0`); dense `2.0` entities; `InsertMany`; `MockDatabase`; runtime multi-DB support. |
| **Weaknesses** | Rust-authored DDL hides plain SQL diffs from static linters; proc-macro compile cost; shifts some checks from compile time to runtime; `1.x`->`2.0` `ExprTrait` migration churn. |
| **Opportunities** | Clean async ORM target for multi-database Rust repos edited inside Sharbh worktrees. |
| **Threats** | Proc-macro bloat if leaked into `srxd`; unreadable migration reviews on critical schemas; accidental `openssl-tls` feature selection. |

### Strategic Takeaways

* **SO:** Support SeaORM as a first-class workspace target (`ADR-0002`, `ADR-0007`) while keeping `srxd` on lean parameterized `sqlx`/`rusqlite`.
* **WO:** Preview Rust-authored `sea-orm-migration` DDL on ephemeral `DbBranchProvider` DBs so reviewers inspect exact emitted SQL.
* **ST:** Force `runtime-tokio-rustls` in Cargo configs and isolate any future optional SeaORM plugin behind a first-party trait.
* **WT:** Never replace plain SQL migrations in Sharbh's own internal SQLite stores with opaque Rust DDL builders.

---

## Competitive Positioning and TCO

| Dimension | `SeaORM` (`2.0.4`) | Alternatives (`Diesel`, `sqlx`, `rusqlite`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | Same OSS terms; `rusqlite` simpler locally | Zero fee; target-repo `Foundation` |
| **Idle Footprint** | `0 MB` in `srxd` (not linked internally) | `rusqlite` lowest compile/runtime weight | `rusqlite`/`sqlx` core; SeaORM target |
| **Offline / Air-Gap** | `MockDatabase` + SQLite run offline | `Diesel` checks offline via `schema.rs` | Sandboxed ephemeral DB tests |
| **Extensibility** | Dynamic runtime multi-DB + `sea-query 1.0` | `Diesel` compile-time DSL; `sqlx` raw SQL | Optional trait-isolated adapters |
| **Governance / License** | `MIT OR Apache-2.0` (`SeaQL/sea-orm`) | Permissive OSS mix | `MIT` core (`srxd` separate) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Async Rust Web Dev** | Ship one app across SQLite, Postgres, MySQL | `1.x` enum boilerplate & `async-std` legacy | Medium (`1.x`->`2.0` `ExprTrait` shift) | `Edition 2024` dense entities |
| **Autonomous Test Agent** | Test query logic without Docker DBs | Spinning Postgres per test is slow | Low via `MockDatabase` | Fast offline sandbox tests |
| **Security / Schema Reviewer** | Audit exact DDL diffs before deploy | Rust migrations hide raw SQL text | Low with ephemeral SQL preview | `DbBranchProvider` dry-run |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue DB endpoint intercepts connection pool | `runtime-tokio-rustls` TLS verification | Local dev TLS-off flags |
| **Tampering** | Unreviewed Rust DDL alters prod schema | Ephemeral migration preview + Git review | Subtle conditional branch in Rust DDL |
| **Repudiation** | Unlogged bulk `InsertMany` or delete | `srx-audit.db` + DB audit logs | Direct external CLI run |
| **Information Disclosure** | Unparameterized `sea-query` raw string | Typed `ExprTrait` / `sqlx` binding | Developer uses raw interpolated SQL |
| **Denial of Service** | Unbounded `.with()` loader triggers huge fetch | Explicit pagination + pool caps | Missing LIMIT on custom query |
| **Elevation of Privilege** | Agent migrates live prod `DATABASE_URL` | Ephemeral DB default + stripped prod env | Explicit user override |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Runtime column mismatch escapes build** | Medium | Medium | One query endpoint | `MockDatabase` + ephemeral DB test | Fix entity attribute and re-test |
| **Opaque Rust DDL hides breaking drop** | High | Medium | Database schema | Preview emitted SQL on branch DB | Require explicit rollback migration |
| **`1.x` -> `2.0` `ExprTrait` compile break** | Low | High | Repo upgrade PR | `cargo check` diagnostics | Import `ExprTrait` / update `InsertMany` |
| **Proc-macro bloat slows `srxd`** | Medium | Low | Core build duration | CI `cargo tree` boundary gate | Keep SeaORM outside `srxd` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Async Rust web and service engineers building portable applications across SQLite, PostgreSQL, MySQL, and MariaDB (`10,045` stars). |
| **Positioning & Messaging** | Runtime-database-agnostic Rust `Edition 2024` ORM (`2.0.4`) featuring dense entities, `.with()` relation loading, `InsertMany`, and `MockDatabase`. |
| **Distribution & Acquisition Channels** | `crates.io` (`sea-orm`, `sea-orm-cli`), GitHub (`SeaQL/sea-orm`), SeaQL official documentation (`sea-ql.org`), and Rust web frameworks. |
| **Pricing, Packaging & Monetization** | Dual permissive `MIT OR Apache-2.0` (`$0` open-source crates); SeaQL commercial sponsorships or enterprise support metrics remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up `cargo add` adoption aided by `sea-orm-cli generate entity --entity-format dense` scaffolding from existing SQL schemas. |
| **Ecosystem, Partnerships & Moats** | Deep integration across `sea-query` `1.0`, `sqlx` `0.9`, `tokio`, Axum, Actix, and Poem builds a strong async Rust ecosystem moat. |
| **Retention, Expansion & Risks** | Rust-authored DDL hides raw SQL diffs, proc-macros inflate compile times, and `1.x` to `2.0` `ExprTrait` shifts create upgrade friction. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Recognize `SeaQL/sea-orm` (`MIT OR Apache-2.0`) as a `Foundation` workspace target (`ADR-0002`, `ADR-0007`) and place any optional adapter behind a first-party Sharbh trait.
* **Permissive fallback and supply-chain governance:** Enforce `runtime-tokio-rustls` to block `openssl-sys`, preview `sea-orm-migration` SQL on `DbBranchProvider` ephemeral DBs, and gate `srxd` via `cargo tree` CI checks.
* **Boundary messaging:** Keep Sharbh's own `MIT` `srxd` metadata on plain parameterized `sqlx`/`rusqlite` SQL for fast builds and clear DDL diffs while serving SeaORM user repositories seamlessly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT OR Apache-2.0` async Rust ORM aligned with `Edition 2024`, `tokio`, `sea-query` `1.0`, and `sqlx` `0.9`.
* `2.0` dense entity format and `InsertMany` fix major 1.x ergonomic pain points for multi-database Rust repos.

### How Sharbh Outperforms or Uses It

* **Reused as a `Foundation` (`ADR-0002`, `ADR-0007`):** Supported first-class workspace-target crate for SeaORM-based repositories (while Sharbh's internal `MIT` metadata crates use direct parameterized `sqlx`/`rusqlite` SQL for minimal compile footprint and readable DDL diffs).
* **Sandboxed migration previews:** Agents editing `sea-orm-migration` crates execute generated SQL safely against ephemeral SQLite or `DbBranchProvider` test databases before proposing diffs.
* **Trait-isolated adapters:** Any future SeaORM integration inside optional plugins wraps behind a first-party Sharbh repository trait per `AGENTS.md` Section 2.

### Structural Weaknesses Sharbh Refuses to Inherit

* Using Rust-authored DDL inside Sharbh's own internal SQLite schemas where plain SQL migration files audit cleanly.
* Bloating `srxd` compile times with ORM proc-macro crates unused by the core daemon.

---

## Primary Sources

* [SeaQL/sea-orm GitHub repository](https://github.com/SeaQL/sea-orm)
* [SeaORM 2.0 official release blog and docs](https://www.sea-ql.org/SeaORM/)
* [SeaORM 2.0 dense entity format guide](https://www.sea-ql.org/blog/)
* [sea-orm-cli documentation on crates.io](https://crates.io/crates/sea-orm-cli)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
