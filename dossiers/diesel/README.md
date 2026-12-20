# Diesel

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [diesel-rs/diesel](https://github.com/diesel-rs/diesel)
* **Access & License:** Open-source, **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** compile-time-checked ORM & query builder + **`diesel_cli`** (`PostgreSQL`, `MySQL`, `SQLite`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Diesel**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `diesel-rs/diesel` | SPDX `Apache-2.0` | release `v2.4.1` | stars `14,308` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Diesel (`diesel-rs/diesel`, `v2.4.1`) is a mature `MIT OR Apache-2.0` **compile-time-checked Rust ORM and query builder** that rejects mismatched column names, missing joins, and invalid type conversions during `cargo check` with zero live database needed at compile time.

* **Generated `schema.rs` DSL:** `diesel_cli` writes `diesel::table!` macros matching database columns and types so queries validate statically offline.
* **`v2.4` native database views (`view!`):** Adds first-class `view!` macro generation (`include_views = true` in `diesel.toml`) preventing accidental write queries against SQL views.
* **Plain versioned SQL migrations:** `diesel migration generate` and `diesel migration run` manage readable `up.sql`/`down.sql` files tracked straight in Git.
* **Expanded `v2.4` type inference:** Integrates `jiff` time-library support alongside `chrono` and refines reusable query-fragment typing via `#[dsl::auto_type]`.
* **Declarative `diesel.toml` config:** Configures `[print_schema]` (`file = "src/schema.rs"`, `with_docs = true`, `include_views = true`) automatically on migration runs.
* **Backend compile-time checks:** Optional `#[diesel(check_for_backend(diesel::sqlite::SqliteConnection))]` validates struct-to-column compatibility per database engine.
* **`sqlite-bundled` CLI portability:** `diesel_cli --no-default-features --features "sqlite-bundled"` removes external system `libsqlite3` setup friction.
* **Abstract multi-backend query DSL:** Shares identical Rust query idioms across `SQLite`, `PostgreSQL`, and `MySQL` connections (`SqliteConnection`, `PgConnection`).
* **Strong compile-time safety without live DB:** Unlike `sqlx::query!`, once `schema.rs` is committed, CI and sandboxed agents type-check every query completely offline.
* **Async companion (`diesel-async`):** Core Diesel stays synchronous; Tokio services pair with `diesel-async` externally when async pools are required.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Companion (`diesel_cli`) | `diesel setup`, `migration generate/run/revert`, and `print-schema`. |
| TUI | Not shipped | Library crate and CLI only. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Indirect (`rust-analyzer`) | Full compile-time diagnostics surface via standard `rustc`/`rust-analyzer`. |
| Web | Not shipped | Backend library crate paired with Axum/Actix/Rocket services. |
| Mobile | Not shipped | Library only (embedded SQLite builds possible). |
| Tablet | Not shipped | Same Rust library embedding path. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment variable:** Reads `DATABASE_URL` (via `dotenvy` or shell env) during `diesel setup`, `migration run`, and `print-schema`.
* **CLI features:** `--no-default-features --features "postgres"` or `"sqlite-bundled"` tailors `diesel_cli` binary builds.
* **Config keys (`diesel.toml`):** `[print_schema]` supports `file`, `with_docs`, and `v2.4` `include_views = true`.

---

## Architecture

```mermaid
flowchart LR
    SQL["Plain SQL Migrations (up.sql / down.sql)"] --> CLI["diesel_cli (v2.4 / diesel.toml)"]
    CLI --> DB["Dev / Ephemeral Worktree DB"]
    DB --> Print["diesel print-schema (include_views = true)"]
    Print --> Schema["src/schema.rs (table! / view! Macros)"]
    Schema --> Compile["cargo check (Offline Compile-Time Proof)"]
    Compile --> App["Target Rust App (SQLite / Postgres / MySQL)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v2.4.1` holds `14,308` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Offline check advantage:** `0` live DB sockets or network credentials required during `cargo check` once `src/schema.rs` is committed.
* **Measured compile/query benchmarks:** Upstream emphasizes near-zero runtime overhead vs. handwritten SQL; exact compile-time delta on Sharbh crates stays `unmeasured` because `srxd` uses `sqlx`/`rusqlite` directly.

---

## Architectural Trade-offs, Security & User Pain Points

* **Synchronous core API:** Blocking calls cannot run directly on `srxd`'s Tokio event loop without `spawn_blocking` or external `diesel-async`.
* **Live DB needed to regenerate `schema.rs`:** `diesel print-schema` introspects an active database rather than diffing static SQL files offline.
* **Verbose trait-solver errors & compile cost:** Deeply nested DSL queries inflate incremental compile times and emit intimidating `rustc` trait bounds.
* **Schema drift if `schema.rs` lags migrations:** Editing `up.sql` without re-running `diesel migration run` lets `schema.rs` fall out of sync.
* **Unnecessary inside `srxd`:** Sharbh's compact SQLite metadata tables stay simpler and faster to compile with direct parameterized SQL (`rusqlite`/`sqlx`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Rock-solid `MIT OR Apache-2.0` compile-time query safety, readable plain SQL migrations, `v2.4` `view!` safety, and offline `schema.rs` checking.

### How Sharbh Outperforms or Uses It

* **Reused as a `Foundation`:** Supported first-class workspace-target ORM/migration crate for Diesel-based repositories (keeping Sharbh's own async `srxd` crates on parameterized `rusqlite`/`sqlx` SQL).
* **Sandboxed offline checking:** Agents editing Diesel repositories verify query correctness offline via `cargo check` inside CoW worktrees with zero DB credentials.
* **Ephemeral migration targets:** Optional `diesel_cli` runs execute against per-worktree ephemeral DBs behind `DbBranchProvider`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Introducing synchronous blocking Diesel calls onto `srxd`'s Tokio event loop.
* Requiring live production database access inside automated agent type-checking loops.

---

## Primary Sources

* [diesel-rs/diesel GitHub repository](https://github.com/diesel-rs/diesel)
* [Diesel official documentation and guides](https://diesel.rs/guides/)
* [Diesel 2.4 views and auto_type changelog](https://diesel.rs/changelog/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [SeaORM Dossier](../seaorm/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
