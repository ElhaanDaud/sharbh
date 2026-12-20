# SeaORM

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [SeaQL/sea-orm](https://github.com/SeaQL/sea-orm)
* **Access & License:** **MIT OR Apache-2.0** (`SeaQL/sea-orm`)
* **Language / Stack:** Async **Rust** ORM built on `sqlx` and `sea-query`, plus `sea-orm-cli`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SeaORM**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SeaQL/sea-orm` | SPDX `Apache-2.0` | release `2.0.4` | stars `10,044` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SeaORM is an async, dynamic Rust ORM layered over `sqlx` and `sea-query` for building database-portable applications.

* **Cross-database Rust migrations:** Authors schema migrations directly in Rust using `sea-query` DDL abstractions instead of raw dialect-specific SQL strings, enabling one migration crate to target SQLite, PostgreSQL, and MySQL.
* **Async runtime alignment:** Runs natively on Tokio through `sqlx` without introducing a separate blocking thread pool per query.

---

## Architectural Trade-offs & Limitations

* **Static inspection friction:** Because migrations are written as Rust code rather than plain SQL files, generic SQL linters, AST read-only analyzers, and non-Rust agents cannot diff or verify exact DDL output without compiling and running the migration crate.
* **Higher runtime abstraction:** Dynamic query building shifts some schema mismatches from compile time to runtime compared to `sqlx::query!` or Diesel's `schema.rs` DSL.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an `MIT OR Apache-2.0` async Rust ORM option when a target workspace prioritizes portable cross-database Rust entities and migrations over raw SQL.
* Inherits `sqlx`'s async connection pooling and parameterized query execution.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Supported workspace-target Rust ORM/migration crate for SeaORM-based repositories (while Sharbh's internal crates prefer direct parameterized `sqlx` SQL for inspectability and smaller compile surface).
* **Sandboxed migration previews:** Agents modifying SeaORM migrations validate generated SQL safely against ephemeral local SQLite or `DbBranchProvider` test databases before proposing diffs for review.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never uses opaque Rust-authored DDL inside Sharbh's own internal metadata schema where plain SQL migrations provide clearer diff auditing.
* Keeps ORM dependencies scoped to target crates so `srxd` stays minimal and fast to compile.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
