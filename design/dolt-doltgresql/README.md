# Dolt / DoltgreSQL + dolt-mcp

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dolthub/dolt](https://github.com/dolthub/dolt)
* **Access & License:** **Apache-2.0** (`dolthub/dolt`, `dolthub/doltgresql`, `dolthub/dolt-mcp`; optional DoltHub cloud hosting is commercial and separate)
* **Language / Stack:** Go (storage engine over prolly trees, MySQL-wire Dolt, Postgres-wire DoltgreSQL 1.0, and `dolt-mcp` MCP server with `--doltgres` flag)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dolt / DoltgreSQL + `dolt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dolthub/dolt` | SPDX `Apache-2.0` | release `v2.8.6` | stars `25,166` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dolt and DoltgreSQL implement Git-style version control directly inside relational SQL databases using structural sharing over prolly trees.

* **Zero-cloud local branching:** Supports instant schema-plus-data branches, commits, row-level diffs, merges, and rollbacks directly over SQL with zero cloud APIs or Docker-per-branch overhead.
* **DoltgreSQL 1.0 (August 2026):** Ships a Postgres-wire-compatible release positioned as "Git for Postgres," paired with `dolt-mcp` (`--doltgres`) so coding agents can create branches, inspect diffs, and reset failed migrations via MCP.
* **Go rewrite / C-extension limit:** Because DoltgreSQL is **not** a fork of upstream PostgreSQL's C codebase — it is a clean-room Go engine built over prolly trees — **it cannot dynamically load native C `.so` PostgreSQL extensions** such as **`PostGIS`**, **`pgcrypto`**, or **`pgvector`**. Every PostgreSQL type, operator, and extension function must be reimplemented in Go; PostGIS support remains an active roadmap item post-1.0 rather than a drop-in C extension.

---

## Architectural Trade-offs & Limitations

* **Out-of-process Go runtime:** Cannot be linked natively inside a pure-Rust binary; requires supervising a local Go server process (Unix socket or localhost port) per database instance.
* **Native Postgres extension gap:** Workloads relying on C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`) or exact upstream PostgreSQL internals (specific RLS/trigger edge cases or planner behavior) cannot run unmodified on DoltgreSQL 1.0.
* **Memory and GC profile:** Supervising idle Go database daemons consumes more RAM than embedded SQLite/DuckDB when no branching database is active.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Only permissive `Apache-2.0` relational database family delivering truly offline, local-first Git-style branching, diffing, and merging of both schema and data without cloud control planes (unlike Neon or hosted Supabase branching).
* Matches Sharbh's parallel git-worktree agent model: each agent worktree can test destructive migrations on an isolated SQL branch and discard or merge cleanly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Wired behind Sharbh's frozen `DbBranchProvider` trait as a lazily spawned local DB-per-worktree backend using dynamic Unix sockets/ports and automatic lease-based garbage collection when a worktree exits.
* **Extension-aware routing:** When a target project requires native C `.so` PostgreSQL extensions (`PostGIS`, `pgcrypto`, `pgvector`), Sharbh does not silently fall back to incompatible emulation — it documents/routes those repos to real PostgreSQL via logical replication or explicit external `DbBranchProvider` targets.
* **Policy-gated MCP access:** Any `dolt-mcp` invocation crosses Sharbh's single `AgentPolicyGate` hop with `Cedar` authorization so agent branches cannot mutate protected base branches directly.
* **Zero idle tax:** Solo repos that do not use Dolt/DoltgreSQL never spawn the Go daemon, keeping `srxd` idle RSS under `<50 MB`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds a Go runtime inside Sharbh's core `MIT` Cargo graph.
* Never assumes DoltgreSQL can load upstream PostgreSQL C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`).
* Never leaves orphaned per-worktree database processes running without lease-based GC and dynamic socket cleanup.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
