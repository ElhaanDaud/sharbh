# SQLx (`transact-rs/sqlx`)

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [transact-rs/sqlx](https://github.com/transact-rs/sqlx) *(renamed from `launchbadge/sqlx`)*
* **Access & License:** Open-source, **Apache-2.0 OR MIT**
* **Language / Stack:** Pure **Rust** async SQL toolkit + compile-time checked `query!` macros + `sqlx-cli` (PostgreSQL, MySQL, SQLite)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `transact-rs/sqlx` | SPDX `Apache-2.0` | release `v0.9.1` | stars `17,884` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sqlx-cli` manages offline query caches (`cargo sqlx prepare`), database create/drop, and versioned SQL migrations. |
| **TUI** | None | Embeddable Rust SQL crate and migration CLI. |
| **Desktop GUI** | Library | Optional external DB connector (`Postgres`/Dolt/Neon); core local stores use bundled `rusqlite`. |
| **IDE** | Indirect | `query!` macro surfaces SQL syntax/type errors directly in `rust-analyzer`. |
| **Web** | None | Async native runtime crate (`tokio` / `async-std`). |
| **Mobile** | Partial | SQLite backend works on mobile targets; core local DB prefers `rusqlite`. |
| **Tablet** | Partial | Same as mobile. |
| **TV** | None | Storage/DB toolkit only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Org transfer verified:** Upstream migrated from `launchbadge/sqlx` to **`transact-rs/sqlx`** (`v0.9.1`).
* **Offline CI mode:** `SQLX_OFFLINE=true` compiles `query!` macros strictly from checked-in `.sqlx/` JSON metadata with zero live database needed during builds.
* **Built-in migrator:** `sqlx::migrate!()` embeds versioned plain-SQL files directly into binaries with SHA-384 checksum verification.

---

## Core Concepts and Technical Mechanisms

* **Raw SQL with compile-time checking:** Validates real PostgreSQL, MySQL, and SQLite queries (syntax, columns, nullability, types) directly against live schemas or `.sqlx/` offline caches — zero heavy ORM DSL obscuring SQL plans.
* **Async native wire drivers:** Implements pure-Rust async drivers for PostgreSQL and MySQL (plus threaded `libsqlite3` worker pooling for SQLite) compatible with `tokio` and `rustls`.
* **Built-in connection pooling:** Manages `Pool<DB>` sizing, idle timeouts, health checks, and transactional `Transaction<'_, DB>` lifetimes cleanly.
* **Checksummed SQL migrations:** Tracks applied migration versions and checksums inside `_sqlx_migrations` to detect accidental post-apply edits.
* **Zero-ORM portability:** Lets engineering teams and coding agents read and write standard SQL directly rather than learning bespoke query builders.

```mermaid
flowchart LR
    Sql["Plain SQL Queries + Migrations"] --> Macro["sqlx::query! (Compile-Time Check)"]
    Cache[".sqlx/ Offline Metadata"] --> Macro
    Macro --> Pool["Pool (Postgres / MySQL / SQLite)"]
    Pool --> Mig["sqlx::migrate! (SHA-384 Checksums)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `17,884` GitHub stars (`transact-rs/sqlx`, `v0.9.1`, pushed `2026-12-18`).
* **Local SQLite overhead vs. `rusqlite`:** Sync bundled `rusqlite` avoids async thread-pool channel hops on single-writer local WAL stores (`srx-kernel.db`, `srx-audit.db`); exact comparative latency benchmarks remain `Unmeasured` inside Sharbh's CI suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure parameterized SQL driver; prevents SQL injection automatically when binding arguments (`$1`, `?`). *Caution:* Raw `sqlx::query(&format!(...))` bypasses parameterization and reintroduces injection.
* **CVEs and advisories:** Monitor historical `sqlx` advisories (for example SQLite/TLS dependency pins and pool edge cases) via `cargo-audit` / `rustsec`. Keep `sqlx` isolated from minimal `srxd` builds.
* **Compile-time DB friction (pain point):** `query!` macros break offline builds unless developers remember to regenerate `.sqlx/` via `cargo sqlx prepare`.
* **Repo transfer churn (pain point):** Old `launchbadge/sqlx` links/docs redirect to `transact-rs/sqlx` (`v0.9.1`).
* **SQLite async mismatch (pain point):** Wrapping SQLite's synchronous C API behind async task channels adds complexity for single-writer local WAL apps compared to dedicated `rusqlite` writer threads.

---

## Architectural Trade-offs and Limitations

* **Not Sharbh's core `srx-store` engine:** Local ACID stores (`srx-kernel.db`, `srx-audit.db` hash chain, `srx-index.db`) use bundled **`rusqlite`** with dedicated writer threads for predictable `FULL`/`NORMAL` `WAL` sync semantics and zero async-macro overhead.
* **Heavy feature graph:** Enabling `postgres` + `mysql` + `macros` + `tls-rustls` swells compile times outside optional DB-connector crates.
* **Macro maintenance burden:** Keeping `.sqlx/` caches synchronized across parallel worktree PRs invites merge conflicts unless automated.

---

## How Sharbh Surpasses or Uses This

### What Makes SQLx Effective Today

* Best-in-class `MIT OR Apache-2.0` pure-Rust async SQL toolkit (`17.8k+` stars, `v0.9.1`) with compile-time query verification, offline `.sqlx/` mode, and checksummed migrations.

### How Sharbh Outperforms or Uses It

* **Scoped `Foundation` for remote DB connectors (`Interop`/optional):** Uses `transact-rs/sqlx` strictly for optional external Postgres/MySQL/Neon/Dolt integrations and workspace SQL migrations, while keeping core `srx-store` (`srx-kernel.db` `54` tables, `srx-audit.db` `7`-table RFC 8785 `JCS` hash chain) on lean bundled **`rusqlite`** (`ADR-0002`, `ADR-0007`). Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Async thread-pool overhead for single-writer local SQLite `WAL` audit chains.
* Pulling Postgres/MySQL wire drivers into minimal `<50 MB` `srxd` builds.
* Using `format!()` string interpolation inside SQL queries.

---

## Primary Sources

* [SQLx GitHub Repository (`transact-rs/sqlx`)](https://github.com/transact-rs/sqlx)
* [SQLx Crate Docs](https://docs.rs/sqlx)
* [SQLx Releases (`v0.9.1`)](https://github.com/transact-rs/sqlx/releases)
* [SQLx Offline Mode Docs](https://github.com/transact-rs/sqlx/blob/main/sqlx-cli/README.md)

---

## Cross-References

* [Diesel Dossier](../diesel/README.md)
* [SeaORM Dossier](../seaorm/README.md)
* [Dolt / DoltgreSQL Dossier](../dolt-doltgresql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
