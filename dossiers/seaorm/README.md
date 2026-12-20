# SeaORM

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [SeaQL/sea-orm](https://github.com/SeaQL/sea-orm)
* **Access & License:** **`MIT OR Apache-2.0`** (`SeaQL/sea-orm`; GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** Async **Rust** ORM (**Edition 2024**) layered over **`sea-query` 1.0**, **`sqlx` 0.9**, and **`tokio`**, plus `sea-orm-cli`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SeaORM**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SeaQL/sea-orm` | SPDX `Apache-2.0` | release `2.0.4` | stars `10,044` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT OR Apache-2.0` async Rust ORM aligned with `Edition 2024`, `tokio`, `sea-query` `1.0`, and `sqlx` `0.9`.
* `2.0` dense entity format and `InsertMany` fix major 1.x ergonomic pain points for multi-database Rust repos.

### How Sharbh Outperforms or Uses It

* **Reused as a `Foundation`:** Supported first-class workspace-target crate for SeaORM-based repositories (while Sharbh's internal `MIT` metadata crates use direct parameterized `sqlx`/`rusqlite` SQL for minimal compile footprint and readable DDL diffs).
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
