# SQLx (`transact-rs/sqlx`)

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [transact-rs/sqlx](https://github.com/transact-rs/sqlx) *(renamed from `launchbadge/sqlx`)*
* **Access & License:** Open-source, **Apache-2.0 OR MIT**
* **Language / Stack:** Pure **Rust** async SQL toolkit + compile-time checked `query!` macros + `sqlx-cli` (PostgreSQL, MySQL, SQLite)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `transact-rs/sqlx` | SPDX `Apache-2.0` | release `v0.9.1` | stars `17,887` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.9.1` (verified `2026-12-18`, `17,884` stars):** Continues active `Apache-2.0 OR MIT` maintenance after repository transfer from `launchbadge/sqlx` to `transact-rs/sqlx`.
* **Offline macro verification (`SQLX_OFFLINE=true`):** Compiles `query!` macros from checked-in `.sqlx/` JSON metadata with zero live database needed in CI.
* **Checksummed plain-SQL migrations:** `sqlx::migrate!()` embeds versioned SQL scripts and tracks SHA-384 checksums inside `_sqlx_migrations`.
* **Pure-Rust async wire drivers:** Pairs native PostgreSQL/MySQL drivers with `tokio` and `rustls` TLS alongside pooled SQLite workers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `SQLX_OFFLINE=true` | Environment | Builds `query!` macros from `.sqlx/` cache | Mandatory in offline CI builds |
| `cargo sqlx prepare` | CLI (`sqlx-cli`) | Regenerates checked-in `.sqlx/` query metadata | Run only when external DB schemas change |
| `sqlx::migrate!()` | Rust macro | Runs versioned SQL with SHA-384 checksums | Optional external Postgres/Dolt connector |
| Feature `postgres` / `mysql` / `tls-rustls` | Cargo build | Selects async wire drivers and TLS backend | Excluded from core `<50 MB` `srxd` |
| Parameter binding (`$1`, `?`) | Query API | Separates SQL text from user input values | Required; `format!()` SQL forbidden |

---

## Developer Workflow Analysis

1. **Core local stores bypass `sqlx`:** `srx-store` uses synchronous bundled `rusqlite` with dedicated writer threads for `srx-kernel.db` and `srx-audit.db` WAL guarantees.
2. **Optional remote DB connector:** Teams connecting external Postgres, Neon, or Dolt databases opt into `sqlx` with `tls-rustls` outside `srxd`.
3. **Offline CI compile:** Developers run `cargo sqlx prepare` after schema edits so CI compiles with `SQLX_OFFLINE=true` and zero database containers.
4. **Checksummed migration audit:** `sqlx::migrate!()` rejects edited historical migrations via SHA-384 mismatch checks in `_sqlx_migrations`.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Compile-time checked raw SQL (`17,884` stars, `v0.9.1`); `Apache-2.0 OR MIT` pure-Rust drivers with `rustls`; `SQLX_OFFLINE=true` CI builds; SHA-384 checksummed migrations. |
| **Weaknesses** | Heavy feature graph (`postgres`+`mysql`+`macros`) inflates compile times; `.sqlx/` metadata churn conflicts in parallel PRs; async channel overhead mismatches single-writer local SQLite. |
| **Opportunities** | Clean optional connector for external Postgres, Neon, and Dolt databases without pulling heavyweight ORMs into Sharbh. |
| **Threats** | `launchbadge` to `transact-rs` migration link drift; unsafe `format!()` SQL bypassing parameterization; historical TLS/SQLite dependency advisories. |

### Strategic Takeaways

* **SO:** Keep `sqlx` strictly for optional remote Postgres/MySQL/Dolt/Neon connectors while `srx-store` stays on bundled `rusqlite` (`ADR-0002`, `ADR-0007`).
* **WO:** Enforce `SQLX_OFFLINE=true` in CI and regenerate `.sqlx/` atomically on schema PRs.
* **ST:** Keep `sqlx` out of `<50 MB` `srxd` default builds and audit transitive TLS/SQLite crates via `cargo-audit`.
* **WT:** Ban `format!()` string interpolation inside SQL queries through Tier 0 static checks.

---

## Competitive Positioning and TCO

| Dimension | `sqlx` (`v0.9.1`) | Alternatives (`rusqlite`, `diesel`, `sea-orm`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0 OR MIT`) | Same OSS terms; ORMs add DSL learning cost | Zero license fee; raw SQL clarity |
| **Idle Footprint** | Higher compile/runtime graph than `rusqlite` | `rusqlite` minimal sync local footprint | `rusqlite` core; optional `sqlx` |
| **Offline / Air-Gap** | Full via `SQLX_OFFLINE=true` + `.sqlx/` | `rusqlite` needs zero live DB | `AirgapLocal` bundled SQLite |
| **Extensibility** | Postgres, MySQL, SQLite, `migrate!()` | `diesel` strong typed DSL; `sea-orm` async ORM | Optional remote DB `Interop` |
| **Governance / License** | `Apache-2.0 OR MIT` (`transact-rs/sqlx`) | Permissive `MIT`/`Apache-2.0` | `MIT` core + `rusqlite` WAL |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Data Engineer** | Query Postgres/Dolt with compile-time safety | ORMs hide real SQL execution plans | Low; plain SQL survives migrations | Raw `query!` + `SQLX_OFFLINE=true` |
| **Core ADE Maintainer** | Keep local audit WAL fast and deterministic | Async channel hops hurt single-writer SQLite | Low; split `rusqlite` vs. `sqlx` | Sync `rusqlite` in `srx-store` |
| **Parallel Worktree Team** | Avoid merge conflicts on query metadata | `.sqlx/` JSON churn across branches | Low when scoped to connector crate | Isolated optional DB crate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue DB server intercepts remote credentials | `tls-rustls` strict certificate verification | Misconfigured local dev TLS disable |
| **Tampering** | Edited historical migration alters schema silently | `_sqlx_migrations` SHA-384 checksum check | Direct DBA manual table edit |
| **Repudiation** | Untracked agent-issued DDL/DML writes | Route through `srx-audit.db` + policy gate | External CLI bypass |
| **Information Disclosure** | SQL injection via `format!()` query strings | Bound parameters (`$1`, `?`) + lint gate | Developer bypasses `query!` macro |
| **Denial of Service** | Unbounded pool or query exhausts DB connections | Bounded `Pool<DB>` caps and query timeouts | Expensive unindexed user query |
| **Elevation of Privilege** | Over-privileged DB URL granted to agent | Least-privilege read/write roles + proxy | Shared superuser dev credentials |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale `.sqlx/` breaks offline CI** | Medium | High | Connector crate compile | CI `SQLX_OFFLINE=true` failure | Run `cargo sqlx prepare` and commit |
| **SQL injection via `format!()`** | Critical | Low | Remote database data | Tier 0 `ast-grep` / review gate | Convert to bound `$1`/`?` params |
| **Historical migration checksum drift** | High | Low | Startup migration halt | `_sqlx_migrations` mismatch | Revert edit; add new migration |
| **Async pool overhead on local WAL** | Medium | Medium | Slow audit-chain writes | Latency benchmark check | Keep core `srx-store` on `rusqlite` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Production Rust backend teams, async `tokio` service authors, and data engineers who prefer compile-time checked raw SQL over heavy ORM DSLs. |
| **Positioning & Messaging** | Markets pure-Rust async SQL with compile-time `query!` verification, `SQLX_OFFLINE=true` CI support, and SHA-384 checksummed `sqlx::migrate!()` scripts. |
| **Distribution & Acquisition Channels** | `crates.io`, `docs.rs/sqlx`, `transact-rs/sqlx` GitHub (`v0.9.1`, `17,887` stars, transferred from `launchbadge/sqlx`), and `sqlx-cli` (`cargo sqlx prepare`). |
| **Pricing, Packaging & Monetization** | `$0` dual-licensed `Apache-2.0 OR MIT` open-source crate and CLI with zero commercial SaaS or enterprise paywall. |
| **Sales Motion & Adoption Loop** | Developer Cargo adoption triggered by `rust-analyzer` inline SQL error feedback and `SQLX_OFFLINE=true` `.sqlx/` CI determinism. |
| **Ecosystem, Partnerships & Moats** | Largest async raw-SQL Rust community (`17,887` stars), native `postgres`/`mysql`/`tls-rustls` wire drivers, and zero-ORM SQL portability. |
| **Retention, Expansion & Risks** | Heavy feature graph inflates compile times, `.sqlx/` JSON churn causes parallel PR conflicts, and async task channels add friction over sync `rusqlite` on local WALs. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Adopt `transact-rs/sqlx` (`Apache-2.0 OR MIT`) as a scoped `Foundation` crate behind first-party Sharbh DB traits. Limit its scope to optional external Postgres, MySQL, Neon, and Dolt connectors (`ADR-0002`, `ADR-0007`), and keep full attribution inside `MIT` Sharbh code.
* **Fallback hedge and supply-chain governance:** Keep core `srx-store` (`srx-kernel.db` `54` tables, `srx-audit.db` `7`-table RFC 8785 `JCS` hash chain, `srx-index.db`) on synchronous bundled `rusqlite`. Pair that split with `cargo-audit` checks, `SQLX_OFFLINE=true` CI builds, and Tier 0 bans on `format!()` SQL interpolation.
* **Boundary messaging:** Wrap `sqlx` behind optional connector boundaries rather than fork prematurely or pull `postgres`/`mysql` wire drivers into `<50 MB` `srxd` defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes SQLx Effective Today

* Mature `MIT OR Apache-2.0` pure-Rust async SQL toolkit (`17.8k+` stars, `v0.9.1`) with compile-time query verification, offline `.sqlx/` mode, and checksummed migrations.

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
