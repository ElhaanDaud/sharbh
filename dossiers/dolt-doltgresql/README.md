# Dolt / DoltgreSQL + `dolt-mcp`

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dolthub/dolt](https://github.com/dolthub/dolt)
* **Access & License:** Open-source, **Apache-2.0** (`dolthub/dolt`, `dolthub/doltgresql`, `dolthub/dolt-mcp`; optional DoltHub cloud hosting commercial)
* **Language / Stack:** Go storage engine over `prolly trees` (MySQL-wire `Dolt`, Postgres-wire `DoltgreSQL`, `dolt-mcp` MCP server with `--doltgres`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dolt / DoltgreSQL + `dolt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dolthub/dolt` | SPDX `Apache-2.0` | release `v2.8.6` | stars `25,166` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dolt (`v2.8.6`) and DoltgreSQL implement Git-style version control directly inside relational SQL databases using structural sharing over `prolly trees`, delivering offline schema-and-data branching with zero cloud control plane.

* **`prolly tree` structural sharing:** Stores relational rows and schemas in content-addressed Merkle-like B-trees so commits, branches, and diffs share unchanged pages efficiently.
* **Zero-cloud local branching:** Creates isolated schema-plus-data branches, commits, row-level diffs, merges, and rollbacks locally without cloud APIs or Docker-per-branch VMs.
* **Git-like CLI and SQL primitives:** Exposes both CLI commands (`dolt init`, `branch`, `checkout`, `merge`, `log`) and SQL procedures (`DOLT_ADD`, `DOLT_CHECKOUT`, `DOLT_MERGE`, `DOLT_DIFF`).
* **Built-in system tables:** Exposes history and conflicts directly to SQL queries via `dolt_log`, `dolt_branches`, and `dolt_conflicts`.
* **Revision specifiers in DSNs:** Pins connections directly to branches, tags, or commits (for example `/feature-branch` or `~2` ancestry notation) with `REPEATABLE_READ` isolation between heads.
* **MySQL and PostgreSQL wire flavors:** Original `Dolt` speaks the `MySQL` wire protocol; `DoltgreSQL 1.0` (August 2026) wraps identical version control in a `PostgreSQL`-compatible wire protocol.
* **`dolt-mcp` agent server:** Translates `MCP` calls (with `--doltgres` mode) so coding agents branch databases, test migrations, diff rows, and reset failures safely.
* **Collaboration remotes:** Pushes and pulls database states across `DoltHub`, S3, or local filesystem remotes like Git repositories.
* **Critical Go rewrite limit:** `DoltgreSQL` is a clean-room Go engine—**not** a fork of upstream PostgreSQL C code—so it **cannot dynamically load native C `.so` extensions** (`PostGIS`, `pgcrypto`, `pgvector`).
* **Permissive `Apache-2.0` family:** All core engines and `dolt-mcp` carry `Apache-2.0` terms.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `dolt` / `doltgres` Go CLI managing init, branches, diffs, merges, remotes, and `sql-server`. |
| TUI | None | Interactive SQL shell (`dolt sql`) and CLI diffs; no full-screen TUI. |
| Desktop GUI | None | Connects via standard SQL GUIs (`TablePlus`, `DataGrip`, `DBeaver`, `psql`). |
| IDE | Partial | Integrates with coding agents via `dolt-mcp` (`--doltgres`). |
| Web | Partial | Commercial/hosted `DoltHub` portal offers GitHub-style data PR views externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Server flag:** `dolt sql-server` serves wire-compatible `MySQL` or `PostgreSQL` (`DoltgreSQL`) connections over localhost TCP or Unix sockets.
* **`MCP` mode toggle:** `dolt-mcp --doltgres` switches the official `MCP` server from `MySQL` Dolt semantics to `PostgreSQL` `DoltgreSQL` semantics.
* **Branch-qualified DSN:** Append `/<branch>` or commit ancestry syntax inside connection strings to isolate concurrent agent worktrees cleanly.
* **Extension compatibility trap:** Native PostgreSQL C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`) fail to load on `DoltgreSQL` because every type and function must be reimplemented in Go.

---

## Architecture

```mermaid
flowchart LR
  WT1["Agent Worktree A"] --> Trait["DbBranchProvider Trait (srx-vcs / srx-kernel)"]
  WT2["Agent Worktree B"] --> Trait
  Trait --> MCP["dolt-mcp (--doltgres) + Cedar Gate"]
  MCP --> Go["Dolt / DoltgreSQL Go Server (UDS / Dynamic Port)"]
  Go --> Prolly["Prolly Tree Storage (Branches / Diffs / Merges)"]
  Go --> Ext["C .so Extensions Not Supported: Route to Real Postgres"]
```

* Isolating `Dolt` behind `DbBranchProvider` delivers true offline DB-per-worktree branching without leaking Go daemons into non-Dolt repos.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `25,166` GitHub stars, release `v2.8.6`, pushed `2026-12-19`, license `Apache-2.0` (`dolthub/dolt`).
* **Runtime footprint:** Supervising idle Go database daemons consumes more RAM than embedded `SQLite`/`DuckDB` when branching databases are inactive.
* **Benchmark note:** Sharbh contains no measured migration-branch latency comparison between `DoltgreSQL` and `Neon` or local `SQLite` snapshots.

---

## Architectural Trade-offs, Security & User Pain Points

* **Out-of-process Go runtime:** Cannot link directly inside pure-Rust `srxd`; requires spawning and garbage-collecting a local Go server process per active DB.
* **Missing native PostgreSQL C extensions:** Projects depending on `PostGIS`, `pgcrypto`, `pgvector`, or exact upstream RLS/trigger/planner internals cannot run unmodified on `DoltgreSQL 1.0`.
* **Idle daemon RAM overhead:** Keeping background Go DB servers resident across dozens of worktrees wastes RAM without lease-based GC.
* **Branch merge conflicts:** Concurrent schema/data migrations still produce row/schema conflicts requiring explicit resolution policies before merge.
* **Mutation safety boundary:** Unscoped `dolt-mcp` access lets agents mutate protected base branches (`main`) unless blocked by `Cedar` policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Only permissive `Apache-2.0` relational database family delivering truly offline, local-first Git-style schema-and-data branching without cloud control planes.
* Aligns cleanly with parallel Git worktrees so every agent tests destructive migrations on an isolated SQL branch.
* Official `dolt-mcp` server lowers integration friction for agentic diffing and rollback.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` (`DbBranchProvider`):** Lazily spawns local `Dolt`/`DoltgreSQL` over dynamic Unix sockets/ports with automatic lease-based GC when a worktree exits.
* **Extension-aware routing:** Routes repos requiring native C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`) to real PostgreSQL via explicit external `DbBranchProvider` targets instead of silently failing on Go emulation.
* **Policy-gated `MCP` access:** Routes `dolt-mcp` through `AgentPolicyGate` and `Cedar` policies protecting base branches from direct agent mutation.
* **Zero idle tax:** Repos without Dolt never spawn the Go daemon, preserving `<50 MB` idle `srxd` RSS.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Go database runtime linked inside Sharbh's `MIT` Cargo graph.
* No false assumption that `DoltgreSQL` loads upstream PostgreSQL C `.so` extensions.
* No orphaned per-worktree database daemons left running without lease GC and socket cleanup.

---

## Primary Sources

* [dolthub/dolt GitHub repository](https://github.com/dolthub/dolt)
* [dolthub/doltgresql GitHub repository](https://github.com/dolthub/doltgresql)
* [Dolt official documentation](https://docs.dolthub.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
