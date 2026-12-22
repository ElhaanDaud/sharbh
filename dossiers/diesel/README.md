# Diesel

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [diesel-rs/diesel](https://github.com/diesel-rs/diesel)
* **Access & License:** Open-source, **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** compile-time-checked ORM & query builder + **`diesel_cli`** (`PostgreSQL`, `MySQL`, `SQLite`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Diesel**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `diesel-rs/diesel` | SPDX `Apache-2.0` | release `v2.4.1` | stars `14,310` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v2.4.1` (verified `2026-12-20`, `14,308` stars):** Advances `diesel-rs/diesel` (`MIT OR Apache-2.0`) with daily-active maintenance across `SQLite`, `PostgreSQL`, and `MySQL`.
* **Native `view!` macro (`v2.4`):** Adds `include_views = true` in `diesel.toml` to prevent accidental write queries against SQL views.
* **Improved typing (`#[dsl::auto_type]` & `jiff`):** Expands reusable query-fragment inference and adds `jiff` time support alongside `chrono`.
* **Portable `sqlite-bundled` CLI:** Lets `diesel_cli --no-default-features --features "sqlite-bundled"` run without system `libsqlite3` setup.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `diesel.toml` `[print_schema]` | Project root | Sets `file`, `with_docs = true`, `include_views = true` | Preserved in Diesel target repos |
| `DATABASE_URL` | Environment | Target DB for `setup`, `migration run`, `print-schema` | Ephemeral worktree DB via `DbBranchProvider` |
| `#[diesel(check_for_backend(...))]` | Rust derive | Validates struct-to-column types per DB engine | Checked offline via `cargo check` |
| `sqlite-bundled` feature | `diesel_cli` | Embeds SQLite without external system libs | Used in isolated agent worktrees |
| `src/schema.rs` (`table!`, `view!`) | Generated file | Enables zero-DB offline compile-time checks | Audited alongside plain `up.sql`/`down.sql` |

---

## Developer Workflow Analysis

1. **Offline type-checking:** Agents editing Diesel repos run `cargo check` inside CoW worktrees with zero live DB sockets or credentials.
2. **Readable SQL migrations:** Engineers review plain `up.sql` and `down.sql` files directly in Git diffs without running Rust DDL builders.
3. **Ephemeral schema refresh:** When migrations change, `diesel_cli` executes against an isolated `DbBranchProvider` dev DB to regenerate `src/schema.rs`.
4. **Core daemon separation:** Sharbh's own async `srxd` metadata stores stay on direct parameterized `rusqlite`/`sqlx` SQL with no sync Diesel blocking.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Mature `MIT OR Apache-2.0` compile-time query safety (`v2.4.1`, `14,308` stars); offline `schema.rs` checking; readable plain SQL migrations; `v2.4` `view!` safety and `jiff` support. |
| **Weaknesses** | Synchronous core blocks Tokio without `spawn_blocking`/`diesel-async`; regenerating `schema.rs` needs a live DB; heavy trait-solver errors and compile cost. |
| **Opportunities** | First-class supported workspace target so agents verify Diesel-based user repos offline without touching production databases. |
| **Threats** | `schema.rs` drifting behind `up.sql` edits; developers importing blocking Diesel calls onto `srxd`'s async event loop. |

### Strategic Takeaways

* **SO:** Support Diesel as a first-class workspace target (`ADR-0002`, `ADR-0007`) verified offline via `cargo check` and ephemeral `DbBranchProvider` DBs.
* **WO:** Keep Sharbh's own async `srxd` stores on direct parameterized `rusqlite`/`sqlx` SQL to avoid blocking calls and DSL compile weight.
* **ST:** Isolate `diesel_cli` migration runs strictly against per-worktree ephemeral databases with zero production credentials.
* **WT:** Prompt agents to regenerate `src/schema.rs` whenever `up.sql` changes so schema drift never lands silently.

---

## Competitive Positioning and TCO

| Dimension | `Diesel` (`v2.4.1`) | Alternatives (`sqlx`, `SeaORM`, `rusqlite`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | Same OSS terms; runtime ORMs shift errors late | Zero fee; target-repo `Foundation` |
| **Idle Footprint** | `0 MB` in `srxd` (not linked internally) | `rusqlite` leanest for local WAL | `rusqlite` core; Diesel target |
| **Offline / Air-Gap** | `cargo check` offline via `schema.rs` | `sqlx` needs `.sqlx/`; `rusqlite` local | Offline agent type-checking |
| **Extensibility** | `table!`, `view!`, `#[dsl::auto_type]`, 3 DBs | `SeaORM` async; `sqlx` raw SQL | Ephemeral `DbBranchProvider` |
| **Governance / License** | `MIT OR Apache-2.0` | Permissive OSS mix | `MIT` core (`srxd` separate) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Backend Developer** | Catch SQL column/type bugs offline | Runtime query errors ship to staging | Low; plain SQL migrations stay in Git | Offline `schema.rs` + `view!` checks |
| **Autonomous Coding Agent** | Verify ORM edits safely without DB creds | Live DB connections break sandboxed runs | Zero inside CoW worktrees | `cargo check` + ephemeral dev DB |
| **ADE Runtime Maintainer** | Keep `srxd` event loop non-blocking | Sync Diesel stalls Tokio tasks | Zero; `srxd` uses `rusqlite` | Clean core vs. target boundary |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue DB URL misleads `diesel_cli` migration | Explicit ephemeral `DbBranchProvider` URL | User exports prod `DATABASE_URL` |
| **Tampering** | Stale `schema.rs` masks broken SQL column | CI check regenerating `schema.rs` on diff | Skipped migration check locally |
| **Repudiation** | Unreviewed schema change applied directly | Plain `up.sql`/`down.sql` reviewed in Git | Manual out-of-band DB edits |
| **Information Disclosure** | `DATABASE_URL` secret leaked to agent prompt | Strip prod DB creds inside `srx-sandbox` | Dev `.env` copied into worktree |
| **Denial of Service** | Blocking Diesel call stalls async executor | Banned inside `srxd`; `spawn_blocking` rule | Unchecked third-party plugin code |
| **Elevation of Privilege** | Agent runs `migration run` against prod DB | Ephemeral local DB default + policy gate | User overrides DB guard explicitly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`schema.rs` drifts from `up.sql`** | Medium | High | Broken runtime query | CI `print-schema` diff check | Re-run migration on ephemeral DB |
| **Blocking call enters Tokio loop** | High | Low | Stalled `srxd` latency | Architecture / review gate | Keep Diesel out of `srxd` |
| **Complex DSL trait error slows fix** | Low | High | Slow agent iteration | `rustc` error output | Keep query helpers small (`auto_type`) |
| **Missing system `libsqlite3`** | Low | Medium | `diesel_cli` install fails | `srx doctor` check | Use `--features sqlite-bundled` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets Rust backend engineers, systems teams, and API maintainers who require compile-time-checked SQL queries across `PostgreSQL`, `MySQL`, and `SQLite`. |
| **Positioning & Messaging** | Positions Diesel (`v2.4.1`) as a safe, zero-overhead Rust ORM and query builder that proves query types offline inside `cargo check`. |
| **Distribution & Acquisition Channels** | Distributes through `crates.io` (`diesel`, `diesel_cli`), GitHub (`diesel-rs/diesel`, `14,310` stars, pushed `2026-12-20`), and Rust `rust-analyzer` IDE loops. |
| **Pricing, Packaging & Monetization** | Dual-licensed `MIT OR Apache-2.0` (SPDX `Apache-2.0`) at `$0` cost with no proprietary enterprise tier (`Undisclosed` sponsorship revenue). |
| **Sales Motion & Adoption Loop** | Spreads organically when teams run `diesel setup`, commit plain `up.sql`/`down.sql` migrations plus `src/schema.rs` (`table!`, `view!`), and gain offline CI checks. |
| **Ecosystem, Partnerships & Moats** | Builds durable moats via `diesel.toml`, `#[dsl::auto_type]`, `jiff` and `chrono` time types, `sqlite-bundled`, and `diesel-async`. |
| **Retention, Expansion & Risks** | Retains mature Rust services strongly, though sync-only core APIs block Tokio loops and stale `src/schema.rs` files drift behind `up.sql` edits. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Honor `diesel-rs/diesel` (`MIT OR Apache-2.0`) as a trusted `Foundation` target for user Rust repositories (`ADR-0002`, `ADR-0007`), and keep plain `up.sql`/`down.sql` and `src/schema.rs` workflows intact.
* **Permissive fallback hedge and governance:** Run `diesel_cli` migrations inside ephemeral per-worktree `DbBranchProvider` databases (`srx-sandbox`), strip production `DATABASE_URL` secrets, and verify `cargo check` offline in CoW worktrees.
* **Boundary messaging:** Keep `srxd` on direct parameterized `rusqlite` and `sqlx` SQL so Sharbh avoids Tokio stalls or premature Diesel forks and supports Diesel targets cleanly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Rock-solid `MIT OR Apache-2.0` compile-time query safety, readable plain SQL migrations, `v2.4` `view!` safety, and offline `schema.rs` checking.

### How Sharbh Outperforms or Uses It

* **Reused as a `Foundation` (`ADR-0002`, `ADR-0007`):** Supported first-class workspace-target ORM/migration crate for Diesel-based repositories (keeping Sharbh's own async `srxd` crates on parameterized `rusqlite`/`sqlx` SQL).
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
