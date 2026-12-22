# DBHub

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [bytebase/dbhub](https://github.com/bytebase/dbhub)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript `MCP` server (`Node.js`), `dbhub.toml` config, `libpg-query` AST classifier, optional local web workbench (`:8080`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DBHub** (`bytebase/dbhub`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytebase/dbhub` | SPDX `MIT` | release `v2.3.0` | stars `4,169` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Node.js` CLI (`dbhub`) with `dbhub.toml`, `--demo`, `--readonly`, and transport flags. |
| **TUI** | None | `stdio`/`HTTP` `MCP` logs only. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Connects to `Claude`, `Cursor`, `VS Code`, `Augment`, and `Sharbh` over `MCP`. |
| **Web** | Partial | Optional local web workbench (`:8080`) tracing executed `SQL` statements. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config file (`dbhub.toml`):** Sets named DB sources, `readonly = true`, `max_rows`, timeouts, and custom parameterized `SQL` tools.
* **Demo flag (`--demo`):** Starts a bundled sample `SQLite` DB for instant local smoke checks.
* **Transport modes:** Serves `stdio` (local subprocess) or `HTTP`/`SSE` for shared gateways.
* **Pinning rule:** Avoid floating `npx @bytebase/dbhub` launches; pin exact versions in lockfiles or images.

---

## Core Concepts and Technical Mechanisms

`DBHub` (`v2.3.0`, `MIT`, `4,164` stars) is a universal `Node.js`/`TS` database `MCP` server built around ultra-lean `~261`-token tool definitions and layered `AST` + engine read-only guardrails across `7` `SQL` engines.

* **Lean `2`-tool default (`~261` tokens):** Exposes just `search_objects` and `execute_sql` instead of bloated per-table schemas.
* **Progressive disclosure (`search_objects`):** Searches schemas, tables, views, columns, and indexes by pattern instead of dumping everything.
* **Multi-statement `execute_sql`:** Runs single or semicolon-separated `SQL` inside transaction bounds returning compact rows.
* **Seven `SQL` engines:** Covers `PostgreSQL`, `MySQL`, `MariaDB`, `SQLite`, `SQL Server`, `Oracle`, and `ClickHouse` via `dbhub.toml`.
* **Layered `readonly = true`:** Combines `libpg-query` `AST` parsing with `BEGIN READ ONLY`, `START TRANSACTION READ ONLY`, and `PRAGMA query_only = ON`.
* **Bounded rows & timeouts:** Enforces `max_rows` caps and timeouts to stop runaway scans and context floods.
* **Opt-in `explain_sql`/`health_check`:** Adds read-only query-plan and pool stats only when turned on.
* **Parameterized custom tools:** Declares reusable safe `SQL` snippets straight inside `dbhub.toml`.
* **Encrypted transport:** Supports `SSH` tunneling and `SSL`/`TLS` connections out of the box.
* **Local trace workbench (`:8080`):** Optional web UI to audit exact `MCP` requests and `SQL` executed by agents.

```mermaid
flowchart LR
  Agent["Coding Agent (Sharbh srx-mcp)"] --> Gate["AgentPolicyGate + Host Cred Injection"]
  Gate --> DBH["DBHub MCP Server (Node.js, MIT, ~261 Tokens)"]
  DBH --> AST["SQL AST Guard (libpg-query / readonly=true)"]
  AST --> Tx["Engine Read-Only Tx + max_rows Cap"]
  Tx --> Engines["Postgres / MySQL / SQLite / Oracle / MSSQL / ClickHouse"]
  DBH --> UI["Optional Local Trace Workbench (:8080)"]
```

---

## Release Notes and Feature Evolution

* **`v2.x` lean-token + `libpg-query` wave:** Cut base tool schema to `~261` tokens and paired `AST` classification with engine `READ ONLY` transactions.
* **`v2.3.0` (`4,164` stars, pushed `2026-12-18`):** Active `MIT` release supporting `7` engines, `dbhub.toml`, `--demo`, and `:8080` workbench.
* **Sharbh intake status (verified `2026-12-20`):** Optional version-pinned **`Interop`** for external/legacy DBs; native Rust guards run locally.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `dbhub.toml` | Config | Named DBs, `readonly`, `max_rows` | External host config |
| `search_objects` + `execute_sql` | `MCP` | `~261`-token lean default surface | Mirrors `srx-mcp` style |
| `readonly = true` | Guard | `AST` + `READ ONLY` tx backstop | Mandatory default ON |
| `--demo` | CLI flag | Bundled sample `SQLite` DB | Smoke test only |
| `:8080` workbench | Local web | Traces executed `SQL` queries | Disabled in headless CI |

---

## Developer Workflow Analysis

1. **Use native Rust locally:** Query `SQLite`, `DuckDB`, and `PostgreSQL` via pure-Rust `sqlparser` + `READ ONLY` tx + `max_rows`.
2. **Pin `DBHub` for legacy DBs:** Attach pinned `DBHub` behind `srx-mcp` only for `Oracle`, `SQL Server`, or `MariaDB`.
3. **Seal DSNs off-guest:** Host egress proxy injects creds so `/proc/<pid>/environ` holds zero raw DSNs.
4. **Enforce `readonly = true`:** Pair `AST` checks with engine `READ ONLY` transactions and `EXPLAIN` caps.
5. **Tag returned rows tainted:** Mark fetched text rows low `TrustRank` against indirect prompt injection.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4,164` GitHub stars, release `v2.3.0`, pushed `2026-12-18`, license `MIT`.
* **Prompt token footprint:** Upstream cites `~261` base tokens (`search_objects` + `execute_sql`), far leaner than per-table `MCP` wrappers.
* **Benchmark note:** Sharbh holds no latency comparison between `DBHub` (`Node.js`) and native Rust `sqlparser` + `rusqlite`/`sqlx` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Node.js`/`TS` boundary:** Adds an external JS process outside Sharbh's pure-Rust workspace.
* **Inspection-only scope:** Lacks schema diffing, migration authoring, or DB-per-worktree branching.
* **Credential concentration:** Holding many prod DSNs inside one `MCP` server widens blast radius if unconfined.
* **No `Cedar` taint tracking:** Returned DB rows can hold prompt-injection text unless labeled low `TrustRank`.
* **Floating `npx` hazard:** Unpinned `npx` launch lines risk `npm` supply-chain drift.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2.3.0` as of `2026-12-20`; DSN concentration and unpinned `npx` stay key risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `MIT` (`4,164` stars, `v2.3.0`); `~261`-token lean `MCP`; `AST` + `READ ONLY` defense; `7` engines incl. `Oracle`/`MSSQL`. |
| **Weaknesses** | External `Node.js` process; inspection-only (no migrations/branches); DSN concentration; floating `npx` docs. |
| **Opportunities** | Reuse `~261`-token progressive-disclosure pattern in pure Rust (`sqlparser` + `READ ONLY`) and bridge legacy DBs (`FF-DB-005`). |
| **Threats** | Unpinned `npx` supply-chain drift and indirect prompt injection inside returned user-generated DB rows. |

### Strategic Takeaways

* **SO:** Attach version-pinned `DBHub` behind `AgentPolicyGate` and `Cedar` for `Oracle`/`SQL Server`/`MariaDB` (`FF-DB-005`).
* **WO:** Build pure-Rust `sqlparser` + `PRAGMA query_only`/`BEGIN READ ONLY` + `max_rows` locally with zero `Node.js` (`ADR-0001`, `ADR-0002`).
* **ST:** Keep raw DSNs off `/proc/<pid>/environ` and mark returned DB rows low `TrustRank` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never use regex-only `SQL` filtering or unpinned `npx` auto-installs inside workers (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `DBHub` (`MIT` `Interop`) | Per-Table `MCP` Wrappers | `Sharbh` Pure Rust (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS) | Mixed OSS/SaaS | `MIT` core (`$0`) | Clean `MIT` core |
| **Idle Footprint** | External `Node.js` process | Variable | Zero extra (`rusqlite`/`sqlx`) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local DBs ok (`SQLite` `--demo`) | Often cloud-tied | Full `AirgapLocal` | Local-first |
| **Tool Schema Cost** | `~261` base tokens | Thousands of tokens | Lean `search` + `exec` | Minimal context |
| **Sharbh Status** | Pinned legacy-DB `Interop` | Discouraged | Built-in `SQLite`/`PG`/`Duck` | `AST` + `READ ONLY` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise Data Dev** | Query `Oracle`/`MSSQL` safely. | Regex filters miss writes. | Zero; pin `DBHub` `v2.3.0`. | `AST` + `READ ONLY` tx. |
| **Agent UX Engineer** | Cut `MCP` tool-schema bloat. | Per-table tools waste tokens. | Zero; `2`-tool pattern. | Progressive disclosure. |
| **Security Engineer** | Keep prod DSNs off workers. | Multi-DB TOML concentrates risk. | Low; host cred injection. | `TrustRank` + proxy. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Floating `npx` pulls rogue build. | Version-pinned install rule. | Verify tarball digest in CI. |
| **Tampering** | Crafted `SQL` bypasses regex guard. | `libpg-query` `AST` + tx lock. | Always keep `READ ONLY` DB role. |
| **Repudiation** | Disputed agent `SQL` query. | `:8080` workbench trace. | Record query hash in envelope. |
| **Information Disclosure** | Multi-DB `dbhub.toml` leaks DSNs. | Host-side cred injection. | Keep zero DSNs in worker env. |
| **Denial of Service** | Full table scan floods context. | `max_rows` + query timeout. | Enforce timeout on DB server too. |
| **Elevation of Privilege** | Prompt injection in DB row text. | Low-`TrustRank` tag. | Gate follow-up tools via `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Floating `npx` supply-chain swap** | Critical | Medium | Cred/DSN theft | Launch policy check | Pin exact version + digest. |
| **DB row prompt injection** | High | Medium | Unsafe follow-up tool | `TrustRank` tag | Require approve on tainted call. |
| **Missing DB-level `READ ONLY` role** | Critical | Low | `AST` bypass mutates DB | Role audit | Backstop every source with RO role. |
| **Unbounded scan context flood** | Medium | High | Token blowout / lag | `max_rows` cap | Enforce row + timeout limits. |
| **`:8080` workbench left exposed** | Low | Medium | Query history leak | Bind policy | Keep `:8080` loopback/off default. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise data developers, platform engineers, and agent UX teams who connect `Claude`, `Cursor`, `VS Code`, and `Augment` to multi-engine `SQL` databases. |
| **Positioning & Messaging** | Universal `MIT` database `MCP` server (`v2.3.0`) built around a `~261`-token `2`-tool surface (`search_objects`, `execute_sql`) and `libpg-query` `AST` guards across `7` engines. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`4,169` stars snapshot on `bytebase/dbhub`), `dbhub.ai`, `Bytebase` blog posts, `--demo` `SQLite` smoke runs, and `npx @bytebase/dbhub` docs. |
| **Pricing, Packaging & Monetization** | Free `MIT` `Node.js` CLI and `MCP` server with `:8080` local trace workbench; commercial upsell ties indirectly to Bytebase's broader database platform (pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-friction PLG: run `dbhub --demo` on bundled `SQLite`, configure `dbhub.toml` with `readonly = true` and `max_rows`, then attach `stdio` or `HTTP`/`SSE` `MCP`. |
| **Ecosystem, Partnerships & Moats** | Covers `PostgreSQL`, `MySQL`, `MariaDB`, `SQLite`, `SQL Server`, `Oracle`, and `ClickHouse` with `SSH`/`TLS` tunnels and tiny `~261`-token progressive disclosure. |
| **Retention, Expansion & Risks** | External `Node.js` runtime weight, lack of schema diffing or DB-per-worktree branching, multi-DB `dbhub.toml` credential concentration, and floating `npx` supply-chain risks. |

### Sharbh Counter-GTM Playbook

* **Optional legacy-DB bridge:** Attach version-pinned `DBHub` behind `AgentPolicyGate`, `Cedar`, and host credential injection strictly for external `Oracle`, `SQL Server`, and `MariaDB` targets (`FF-DB-005`, `ADR-0001`, `ADR-0004`).
* **Zero-lock-in native workflow:** Adopt `DBHub`'s `~261`-token progressive-disclosure pattern inside pure-Rust `sqlparser`, `rusqlite`/`sqlx`, `PRAGMA query_only`, and `BEGIN READ ONLY` for local `SQLite`, `DuckDB`, and `PostgreSQL` (`ADR-0002`, `ADR-0003`).
* **Optional-tool boundary:** Keep `Node.js` and unpinned `npx` auto-installs outside `srxd`. Seal raw DSNs off `/proc/<pid>/environ` and mark fetched rows low `TrustRank` (`ADR-0005`–`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Practical `MIT` reach across `7` engines including legacy `Oracle` and `SQL Server`.
* Lean `~261`-token tool surface via progressive disclosure (`search_objects` before `execute_sql`).
* Reference-grade layered read-only `SQL` checks (`AST` + engine `READ ONLY` tx + `max_rows`).

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Attaches version-pinned `DBHub` behind `AgentPolicyGate`, `Cedar`, and host cred injection strictly for external/legacy DBs (`Oracle`, `SQL Server`, `MariaDB`) (`ADR-0001`, `ADR-0004`, `FF-DB-005`).
* **Native Rust defense-in-depth locally:** Implements `AST` + engine backstops in pure Rust (`sqlparser` + `PRAGMA query_only = ON` / `BEGIN READ ONLY` + row caps + `EXPLAIN`) for local `SQLite`, `DuckDB`, and `PostgreSQL`—zero `Node.js` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **DSN isolation:** Keeps raw connection strings out of `/proc/<pid>/environ` and LLM context, tagging returned rows tainted (`ADR-0005`, `ADR-0006`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No regex-only read-only `SQL` filtering against relational databases.
* No mandatory `Node.js` runtime for local `SQLite`, `DuckDB`, or `PostgreSQL` queries.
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
