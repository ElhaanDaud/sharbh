# Diesel

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [diesel-rs/diesel](https://github.com/diesel-rs/diesel)
* **Access & License:** **MIT OR Apache-2.0** (`diesel-rs/diesel`)
* **Language / Stack:** **Rust** ORM/query builder + `diesel_cli` (PostgreSQL, MySQL, SQLite)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Diesel**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `diesel-rs/diesel` | SPDX `Apache-2.0` | release `v2.4.1` | stars `14,308` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Diesel is a mature `MIT OR Apache-2.0` Rust ORM and compile-time checked query builder driven by generated schema definitions.

* **Compile-time typed DSL:** Uses a generated `schema.rs` (`diesel print-schema`) to reject mismatched column names, missing joins, and invalid type conversions during `cargo check` without requiring a live database at compile time.
* **Versioned SQL migrations:** `diesel migration generate/run` manages plain `up.sql`/`down.sql` migration files tracked in Git.

---

## Architectural Trade-offs & Limitations

* **Synchronous core:** Primary APIs are synchronous; async Tokio integration requires companion crates (such as `diesel-async`) outside core Diesel.
* **Live DB needed to regenerate `schema.rs`:** `diesel print-schema` introspects a live database rather than computing arbitrary declarative diffs offline.
* **Heavy trait-solver compile times:** Complex DSL queries can produce verbose rustc trait errors and slower incremental compilation compared to raw parameterized SQL (`sqlx`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Strict compile-time guarantees backed by zero-network `schema.rs` checking make Diesel dependable for Rust repositories with complex relational invariants.
* Plain SQL migration files remain easy for both humans and coding agents to review statically.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Supported dual-licensed Rust ORM/migration crate for Diesel-based workspaces managed inside Sharbh (without forcing Diesel into Sharbh's own async daemon crates where `sqlx` fits Tokio natively).
* **Offline checkability:** Once `schema.rs` is committed, agents can validate query edits offline using `cargo check` inside sandboxed worktrees without network credentials.
* **Scoped invocation:** Optional `diesel_cli` migration runs execute inside ephemeral per-worktree DB targets behind Sharbh's `DbBranchProvider` abstraction.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never introduces synchronous blocking Diesel calls onto `srxd`'s Tokio event loop.
* Never depends on live production databases during automated agent type-checking loops.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
