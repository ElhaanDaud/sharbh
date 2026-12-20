# SQLx

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [launchbadge/sqlx](https://github.com/launchbadge/sqlx)
* **Access & License:** **MIT OR Apache-2.0** (`launchbadge/sqlx`)
* **Language / Stack:** Pure **Rust** async SQL toolkit + `sqlx-cli` (PostgreSQL, MySQL, SQLite)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SQLx** (`launchbadge/sqlx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `transact-rs/sqlx` | SPDX `Apache-2.0` | release `v0.9.1` | stars `17,884` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SQLx provides async, non-ORM Rust database access, parameterized query execution, versioned raw SQL migrations, and compile-time SQL verification backed by an offline metadata cache.

* **Compile-time query checking:** Macros (`query!`, `query_as!`) validate SQL syntax, parameter types, and result column nullability against database schema metadata during compilation.
* **Deterministic offline builds (`.sqlx/`):** Running `cargo sqlx prepare` writes typed query metadata JSON files under `.sqlx/`. Setting `SQLX_OFFLINE=true` lets CI and air-gapped developer machines compile and type-check SQL without a live database server; `--check` fails CI whenever queries drift from cached metadata.
* **Versioned SQL migrations:** `sqlx migrate add/run` applies plain SQL migration files tracked in Git, giving human reviewers and agents transparent diffs without opaque generated Rust code.

---

## Architectural Trade-offs & Limitations

* **No declarative schema diffing:** Migrations are hand-authored SQL files; SQLx does not automatically diff two arbitrary schemas to synthesize ALTER statements.
* **Live DB required to refresh cache:** Initial `cargo sqlx prepare` runs require a live target database instance (SQLite file or running Postgres/MySQL) whenever query text or schema changes.
* **Raw SQL dialect coupling:** Queries are written in target-engine SQL dialects rather than a cross-engine AST abstraction.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual `MIT OR Apache-2.0` pure-Rust library within Sharbh's Cargo license allowlist and async Tokio runtime.
* Plain parameterized SQL prevents string-concatenation injection classes (such as LiteLLM's `CVE-2026-42208`) while `.sqlx/` enables reproducible offline compilation.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Supported workspace crate for Sharbh's own async database access, storage migrations, and managed Rust target repositories that use SQLx.
* **Offline-first CI contract:** Checking `.sqlx/` into Git with `SQLX_OFFLINE=true` and `cargo sqlx prepare --check` guarantees deterministic builds inside Sharbh's air-gapped worker sandboxes and CI pipelines.
* **Agent-readable SQL migrations:** Plain SQL files inside `migrations/` let Sharbh's coding agents, AST read-only checkers, and diff reviewers inspect schema changes statically without compiling a separate migration binary.
* **Isolated workspace boundaries:** Database drivers stay scoped to storage crates (`srx-store` / worker targets) rather than spreading database connections across UI or policy crates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never permits raw unparameterized SQL string interpolation anywhere in metadata or credential-lookup queries.
* Never makes live network database access mandatory during `cargo build` or offline verification runs.
* Keeps declarative diff generation decoupled so external engines (`Atlas Community`, `DoltgreSQL`) can remain optional `Interop` backends when needed.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
