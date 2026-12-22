# Dolt / DoltgreSQL + `dolt-mcp`

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dolthub/dolt](https://github.com/dolthub/dolt)
* **Access & License:** Open-source, **Apache-2.0** (`dolthub/dolt`, `dolthub/doltgresql`, `dolthub/dolt-mcp`; optional DoltHub cloud hosting commercial)
* **Language / Stack:** Go storage engine over `prolly trees` (MySQL-wire `Dolt`, Postgres-wire `DoltgreSQL`, `dolt-mcp` MCP server with `--doltgres`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dolt / DoltgreSQL + `dolt-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dolthub/dolt` | SPDX `Apache-2.0` | release `v2.8.6` | stars `25,170` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v2.8.6`, pushed `2026-12-19`):** Upstream maintains `25,166` GitHub stars across `Apache-2.0` Go storage engines (`dolt`, `doltgresql`, `dolt-mcp`).
* **`prolly tree` structural sharing:** Stores relational rows and schemas in Merkle-like B-trees so local commits, diffs, and merges reuse unchanged pages.
* **PostgreSQL-wire sibling (`DoltgreSQL 1.0`, August 2026):** Wrapped identical Git-style branching semantics in a clean-room Go PostgreSQL wire server.
* **Official `dolt-mcp` server:** Added `MCP` agent tools (plus `--doltgres` toggle) for safe schema branching, row diffing, and migration rollbacks.
* **Native C extension limit:** Because `DoltgreSQL` is a clean-room Go rewrite, it cannot load native PostgreSQL C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `dolt sql-server` | Server CLI | Serves MySQL or PostgreSQL wire endpoints over localhost/UDS. | Spawned lazily out-of-process behind `DbBranchProvider` trait. |
| `dolt-mcp --doltgres` | MCP server | Exposes branch, diff, commit, and merge tools to agents. | Mediated through `AgentPolicyGate` and `Cedar` branch policies. |
| `/<branch>` / `~2` DSN | Connection | Pins SQL clients to isolated branches or commit ancestry heads. | Maps one database branch to each concurrent Sharbh worktree. |
| `DOLT_ADD` / `DOLT_MERGE` | SQL procs | Runs version-control operations inside standard SQL transactions. | Base branch (`main`) writes blocked by `Cedar` rules. |
| `dolt_log` / `dolt_conflicts` | System tables | Exposes commit history and row merge conflicts to SQL queries. | Read-only inspection surfaced in verification and review panes. |

---

## Developer Workflow Analysis

1. **Initialize versioned DB:** The developer runs `dolt init` (or `doltgres`) and pushes/pulls remotes across local paths, S3, or DoltHub.
2. **Branch per worktree:** Each parallel agent opens a branch-qualified DSN (`/<feature-branch>`) to test destructive schema migrations offline.
3. **Diff and resolve via MCP:** `dolt-mcp` runs row/schema diffs, checks `dolt_conflicts`, and resets failed migrations cleanly without cloud VMs.
4. **Bound safely in Sharbh:** Sharbh wraps `Dolt` behind `DbBranchProvider` with automatic lease GC, `Cedar` protection on `main`, and routing to real Postgres when C `.so` extensions are required.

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

## SWOT Analysis

* **Strengths:** Only `Apache-2.0` relational database family offering offline Git-style schema-and-data branching (`25,166` stars at `v2.8.6`) plus official `dolt-mcp`.
* **Weaknesses:** Out-of-process Go runtime overhead, idle server RAM cost without GC, and inability to load native PostgreSQL C `.so` extensions in `DoltgreSQL`.
* **Opportunities:** Gives Sharbh zero-cloud DB-per-worktree branching behind `DbBranchProvider` for repos that match Go wire semantics.
* **Threats:** Agents calling unscoped `dolt-mcp` can mutate protected base branches, and silent Go-vs-Postgres behavior gaps break migration tests.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Shared localhost SQL ports accept connections from unrelated workspace tasks. | Bind dynamic Unix sockets or scoped ports per worktree lease. |
| Tampering | Unscoped `dolt-mcp` tool calls merge or overwrite `main` database branch. | Block base-branch mutation via `Cedar` policies in `AgentPolicyGate`. |
| Repudiation | Direct SQL writes outside `DOLT_COMMIT` obscure which task altered rows. | Record branch heads and `dolt-mcp` invocations in `srx-audit.db`. |
| Information Disclosure | Branch dumps pushed to external remotes risk leaking seeded PII fixtures. | Keep local branches offline unless explicit egress allowlist permits push. |
| Denial of Service | Orphaned Go DB daemons per worktree exhaust laptop RAM quickly. | Reap idle `DbBranchProvider` processes via automatic lease-based GC. |
| Elevation of Privilege | Untrusted migration scripts execute destructive DDL against shared DBs. | Isolate every agent on its own branch-qualified DSN inside sandbox. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Dolt / DoltgreSQL (`v2.8.6`) | Cloud Branching Postgres (`Neon`) | Sharbh (`DbBranchProvider` + `SQLite`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (DoltHub commercial) | `Apache-2.0` / SaaS control plane | Core `MIT` (`Interop` Go binary) |
| Offline / air-gap mode | Full local branching | Requires cloud control plane | Zero cloud; lazy local spawn |
| C `.so` extensions | Not supported in `DoltgreSQL` | Full upstream Postgres extensions | Routes C-extension repos to Postgres |
| Idle RSS / footprint | Separate Go server per active DB | Cloud-hosted compute | Zero idle tax when repo skips Dolt |
| Agent MCP tooling | Official `dolt-mcp --doltgres` | External MCP wrappers | Policy-gated behind `Cedar` rules |
| Operating cost / TCO | Zero cloud fee; local Go RAM | Cloud compute/storage pricing | Zero idle cost + automatic lease GC |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend migration engineer:** Needs offline schema-and-data branches aligned 1:1 with Git worktrees so failed migrations roll back cleanly.
* **Parallel-agent team:** Needs concurrent agents testing destructive SQL changes without corrupting a shared local database instance.
* **Postgres extension user:** Needs clear detection so `PostGIS`, `pgcrypto`, or `pgvector` repos route to real PostgreSQL instead of failing silently.
* **Switching friction and migration:** Standard MySQL/Postgres wire clients connect via branch-qualified DSNs with minimal app-layer change.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Missing C extension failure | Repo loads `PostGIS`/`pgcrypto`/`pgvector` on `DoltgreSQL` | Broken migrations or runtime crashes | High | Detect extension deps and route repo to real PostgreSQL target. |
| Orphaned DB server leak | Worktree closes without stopping Go `sql-server` | Exhausted RAM and occupied ports | Medium | Enforce lease-based GC and socket cleanup in `srx-kernel`. |
| Base-branch corruption | Unscoped `dolt-mcp` writes straight to `main` | Lost clean database baseline | Critical | Enforce `Cedar` policy prohibiting direct base-branch writes. |
| Silent merge conflict | Two parallel worktrees alter same table rows | Broken migration integration | High | Check `dolt_conflicts` deterministically before Refinery merge. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets backend migration engineers, data-versioning teams, and parallel-agent builders who want offline Git-style schema and row branches for MySQL or Postgres clients. |
| **Positioning & Messaging** | Positions `Dolt` (`v2.8.6`) and `DoltgreSQL 1.0` as the `Apache-2.0` SQL databases teams branch, diff, merge, and fork like Git, paired with `dolt-mcp`. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`dolthub/dolt`, `25,170` stars; `dolthub/doltgresql`; `dolthub/dolt-mcp`), Go CLI binaries, `docs.dolthub.com`, and `DoltHub` remotes. |
| **Pricing, Packaging & Monetization** | Ships `Apache-2.0` local engines and `dolt-mcp` at `$0`; commercial revenue targets hosted `DoltHub` data collaboration and enterprise services (`Undisclosed` exact rates and ARR). |
| **Sales Motion & Adoption Loop** | Lands bottom-up with local `dolt init` and `/<branch>` DSNs, expanding into shared S3 or `DoltHub` remotes and team data pull requests. |
| **Ecosystem, Partnerships & Moats** | Differentiates on `prolly tree` structural sharing, `dolt_log`/`dolt_conflicts` system tables, and `dolt-mcp --doltgres` agent integration. |
| **Retention, Expansion & Risks** | Risks churn when repos expect Go-based `DoltgreSQL` to load native PostgreSQL C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`) or leak orphaned Go daemons. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Wrap `Dolt` and `DoltgreSQL` out-of-process behind `DbBranchProvider` (`srx-vcs` / `srx-kernel`). Route `dolt-mcp --doltgres` through `AgentPolicyGate` and `Cedar` rules (`ADR-0006`, `ADR-0007`) so `main` stays protected.
* **Zero-lock-in land-and-expand path:** Let repos start with branch-qualified DSNs and `dolt_conflicts` checks before `Refinery` merge. Route C-extension repos to real PostgreSQL and keep `srxd` idle RSS under `50 MB` via lease GC.
* **Boundary messaging:** Keep Go database binaries strictly optional and unlinked from Sharbh's `MIT` Cargo graph so non-Dolt repos pay zero daemon memory tax.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
