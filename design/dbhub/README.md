# DBHub

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [bytebase/dbhub](https://github.com/bytebase/dbhub)
* **Access & License:** **MIT** (`bytebase/dbhub`)
* **Language / Stack:** TypeScript MCP server (Node.js)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DBHub** (`bytebase/dbhub`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytebase/dbhub` | SPDX `MIT` | release `v2.3.0` | stars `4,164` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

DBHub is a lightweight `MIT`-licensed universal database MCP gateway designed around defense-in-depth read-only guardrails.

* **Multi-engine coverage:** Connects to PostgreSQL, MySQL, MariaDB, SQLite, SQL Server, Oracle, and ClickHouse through one MCP surface configured via `dbhub.toml`.
* **Layered `readonly = true` enforcement:** Combines an AST-level SQL statement classifier (using `libpg-query` for PostgreSQL) with engine-level read-only transaction backstops (`BEGIN READ ONLY`, `START TRANSACTION READ ONLY`, `PRAGMA query_only = ON`) so mutated statements cannot slip past naive regex filters.
* **Bounded inspection tools:** Enforces configurable `max_rows` result caps and exposes inherently read-only `explain_sql` and `health_check` tools.

---

## Architectural Trade-offs & Limitations

* **Node.js/TS runtime:** Runs out-of-process from Rust and adds a JS runtime boundary for database connections.
* **Inspection only:** Provides read-only safety and query execution without schema migration generation, declarative diffing, or DB-per-worktree branching.
* **Credential concentration:** Configuring multiple database DSNs in a standalone external MCP process still requires strict host secret management so agents cannot read raw connection strings.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical multi-engine coverage (including Oracle and SQL Server) under a clean `MIT` license.
* Reference-quality defense-in-depth read-only pattern: pairing a real SQL AST parser with engine-enforced read-only transaction semantics and `max_rows` caps.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Users connecting to heterogeneous legacy databases (Oracle, SQL Server, MariaDB) can attach a pinned DBHub process behind `AgentPolicyGate`, `Cedar` policies, and host credential injection.
* **Native Rust AST + engine backstop pattern:** For local SQLite, PostgreSQL, and DuckDB inspection, Sharbh implements the exact defense-in-depth pattern natively in Rust — combining SQL AST validation (`sqlparser` / dialect checks), engine-enforced `READ ONLY` transactions (`PRAGMA query_only = ON` / `BEGIN READ ONLY`), row caps, and `EXPLAIN` plans — eliminating Node.js overhead and avoiding unpinned `npx` installs.
* **No raw DSNs inside agent environments:** Connection strings remain isolated from worker `/proc/<pid>/environ` and prompt contexts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never relies on regex-only read-only SQL filtering when connecting agents to relational databases.
* Never bundles Node.js/TS as a mandatory runtime for querying local SQLite, DuckDB, or PostgreSQL databases.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
