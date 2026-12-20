# DBHub

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [bytebase/dbhub](https://github.com/bytebase/dbhub)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript `MCP` server (`Node.js`), `dbhub.toml` config, `libpg-query` AST classifier, optional local web workbench (`:8080`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DBHub** (`bytebase/dbhub`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytebase/dbhub` | SPDX `MIT` | release `v2.3.0` | stars `4,164` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

DBHub (`v2.3.0`), built by `Bytebase`, is an `MIT`-licensed universal database `MCP` server emphasizing ultra-lean tool definitions (~261 base tokens) and defense-in-depth read-only guardrails across seven major SQL engines.

* **Lean two-tool default (~261 tokens):** Exposes just `search_objects` and `execute_sql` by default to avoid wasting thousands of LLM context tokens on bloated tool declarations.
* **Progressive schema disclosure (`search_objects`):** Searches schemas, tables, views, columns, procedures, functions, and indexes iteratively via pattern matching instead of dumping entire schemas into context.
* **Multi-statement `execute_sql`:** Executes single or semicolon-separated SQL statements inside transaction boundaries returning compact formatted text rows.
* **Multi-engine reach:** Connects to `PostgreSQL`, `MySQL`, `MariaDB`, `SQLite` (including built-in `--demo` sample DB), `SQL Server`, `Oracle`, and `ClickHouse` via `dbhub.toml`.
* **Layered `readonly = true` defense:** Pairs AST-level SQL statement classification (including `libpg-query` for `PostgreSQL`) with engine-enforced read-only transaction backstops (`BEGIN READ ONLY`, `START TRANSACTION READ ONLY`, `PRAGMA query_only = ON`).
* **Bounded rows and timeouts:** Enforces configurable `max_rows` caps and query timeouts stopping runaway scans from stalling databases or flooding context windows.
* **Opt-in `explain_sql` and `health_check`:** Adds inherently read-only query-plan inspection and connection-pool/cache-hit reporting only when enabled.
* **Custom parameterized SQL tools:** Lets teams declare reusable, safe parameterized SQL snippets directly inside `dbhub.toml`.
* **Encrypted transport (`SSH` + `TLS`):** Supports `SSH` tunneling and `SSL`/`TLS` connections out of the box.
* **Built-in debug workbench (`:8080`):** Includes an optional local web UI to inspect `MCP` request traces and monitor exact SQL statements run by agents.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `Node.js` CLI (`dbhub`) accepting `dbhub.toml`, `--demo`, `--readonly`, and transport flags. |
| TUI | None | Stdio/HTTP MCP server logs only. |
| Desktop GUI | None | No native desktop app. |
| IDE | Partial | Integrates with `Claude Desktop`, `Claude Code`, `Cursor`, `VS Code`, `Augment`, and `Sharbh` over `MCP`. |
| Web | Partial | Optional local web workbench (`http://localhost:8080`) for tracing executed SQL queries. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config file (`dbhub.toml`):** Declares multiple named database sources, per-source `readonly = true`, `max_rows`, timeouts, and reusable custom parameterized SQL tools.
* **Demo flag (`--demo`):** Boots a bundled sample `SQLite` employee database for instant local smoke tests without external database setup.
* **Transport modes:** Speaks `stdio` (local agent subprocess) or HTTP/SSE transports for shared internal gateways.
* **Pinning rule:** Avoid floating `npx @bytebase/dbhub` invocations; pin exact versions in lockfiles or container images.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent (Sharbh srx-mcp)"] --> Gate["AgentPolicyGate + Host Cred Injection"]
  Gate --> DBH["DBHub MCP Server (Node.js, MIT, ~261 Tokens)"]
  DBH --> AST["SQL AST Guard (libpg-query / readonly=true)"]
  AST --> Tx["Engine Read-Only Tx + max_rows Cap"]
  Tx --> Engines["Postgres / MySQL / SQLite / Oracle / MSSQL / ClickHouse"]
  DBH --> UI["Optional Local Trace Workbench (:8080)"]
```

* Pairing progressive schema lookup with AST classification and engine-level `READ ONLY` transactions prevents mutated queries from slipping past naive regex filters.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,164` GitHub stars, release `v2.3.0`, pushed `2026-12-18`, license `MIT`.
* **Prompt token footprint:** Upstream reports roughly `~261` tokens for default base tool definitions (`search_objects` + `execute_sql`), preserving context space relative to large per-table MCP wrappers.
* **Benchmark note:** Sharbh contains no measured latency comparison between `DBHub` (`Node.js`) and native Rust `sqlparser` + `rusqlite`/`sqlx`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`Node.js`/TS runtime boundary:** Requires an external JS process outside Sharbh's pure-Rust workspace for local database queries.
* **Inspection-only scope:** Lacks declarative schema diffing, migration authoring, or DB-per-worktree branching.
* **Credential concentration risk:** Storing multiple production DSNs inside one standalone external `MCP` process exposes secrets if worker isolation is weak.
* **No `Cedar` taint tracking:** Returned database rows may contain untrusted user-generated strings capable of indirect prompt injection unless marked with low `TrustRank`.
* **Floating `npx` hazard:** Default docs often show unpinned `npx` launch lines vulnerable to npm supply-chain drift.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical `MIT`-licensed reach across seven heterogeneous engines including legacy `Oracle` and `SQL Server`.
* Ultra-lean ~261-token tool surface using progressive disclosure (`search_objects` before `execute_sql`).
* Reference-grade layered read-only SQL enforcement (`AST` parser + engine `READ ONLY` transactions + `max_rows`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Attaches a version-pinned `DBHub` server behind `AgentPolicyGate`, `Cedar` policies, and host credential injection strictly when connecting to external/legacy databases (`Oracle`, `SQL Server`, `MariaDB`).
* **Native Rust defense-in-depth locally:** Implements the exact AST + engine backstop pattern in pure Rust (`sqlparser` + `PRAGMA query_only = ON` / `BEGIN READ ONLY` + row caps + `EXPLAIN`) for local `SQLite`, `DuckDB`, and `PostgreSQL`—zero `Node.js` overhead.
* **DSN isolation:** Keeps raw connection strings out of worker `/proc/<pid>/environ` and LLM prompt contexts, tagging returned rows as tainted data.

### Structural Weaknesses Sharbh Refuses to Inherit
* No regex-only read-only SQL filtering against relational databases.
* No mandatory `Node.js` runtime for querying local `SQLite`, `DuckDB`, or `PostgreSQL` files.
* No unpinned `npx` auto-installs inside Sharbh workers.

---

## Primary Sources

* [bytebase/dbhub GitHub repository](https://github.com/bytebase/dbhub)
* [DBHub official documentation](https://dbhub.ai/)
* [Bytebase engineering blog on DBHub](https://www.bytebase.com/blog/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
