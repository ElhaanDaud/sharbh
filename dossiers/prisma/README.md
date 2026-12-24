# Prisma

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [prisma/orm](https://github.com/prisma/orm) (formerly `prisma/prisma`) | [Prisma Docs](https://www.prisma.io/docs)
* **Access & License:** Core ORM (`prisma/orm`, formerly `prisma/prisma`) **Apache-2.0**; archived local MCP (`prisma/mcp`) unmaintained; official remote MCP (`https://mcp.prisma.io/mcp`) **Proprietary** hosted cloud service (Prisma Cloud ToS, OAuth 2.1)
* **Language / Stack:** **TypeScript / Node.js** (Prisma ORM v7 removed the bundled Rust query engine binary in favor of a pure TypeScript/WASM query compiler)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prisma**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prisma/orm` | SPDX `Apache-2.0` | release `7.10.1` | stars `47,830` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `prisma` CLI handles schema validation, formatting, migration diffs, generation, and seeding. |
| **TUI** | None | Interactive prompts exist for init/migrate; no full-screen terminal UI ships. |
| **Desktop GUI** | None | Visual browsing runs inside browser-based `Prisma Studio`. |
| **IDE** | Full | Official VS Code extension offers schema syntax highlighting, diagnostics, and formatting. |
| **Web** | Full | `Prisma Studio` (local viewer) plus `Prisma Cloud` Console and hosted `mcp.prisma.io`. |
| **Mobile** | None | Backend/data-layer toolkit only. |
| **Tablet** | None | Same web-only console access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Prisma 7 Rust-free pivot:** Replaced the legacy Rust query-engine binary with a native `TypeScript` query compiler, cutting serialization overhead on edge runtimes.
* **MCP architecture split:** Local `prisma/mcp` (`npx prisma mcp`) is archived/unmaintained; active official tooling points to hosted `https://mcp.prisma.io/mcp` (OAuth 2.1).
* **Database URL controls:** Reads `DATABASE_URL` and `DIRECT_URL` env vars for pooled versus migration connections.
* **Non-interactive CI flags:** `prisma migrate deploy` and `prisma validate` support headless checks without TTY prompts.

---

## Core Concepts and Technical Mechanisms

`Prisma` (`Apache-2.0`, ORM `v7`) is a `TypeScript`/`Node.js` database toolkit pairing declarative `schema.prisma` models and versioned SQL migrations with a Rust-free `TypeScript`/`WASM` query compiler.

* **Declarative schema DSL (`schema.prisma`):** Defines tables, indexes, relations, and enums in one versioned file that emits typed clients and SQL migrations.
* **Pure `TS` query compiler (`v7`):** Drops the legacy bundled Rust binary to remove cross-language `JSON`/`FFI` serialization hops.
* **Edge runtime portability:** Targets `Cloudflare Workers`, `Vercel Edge`, `Deno`, and `Bun` without native binary packaging errors.
* **Versioned SQL migrations:** Computes deterministic forward `DDL` diffs and records applied checksums in `_prisma_migrations`.
* **Headless CI commands:** Runs `prisma validate` and `prisma migrate deploy` non-interactively in automated pipelines.
* **Dual connection URLs:** Separates `DATABASE_URL` pooled traffic from `DIRECT_URL` schema-migration connections.
* **Archived local `MCP` (`prisma/mcp`):** Legacy `npx prisma mcp` repo lacks active maintenance and security updates.
* **Hosted cloud `MCP` (`mcp.prisma.io`):** Exposes Postgres provisioning and schema inspection behind proprietary `OAuth 2.1` SaaS terms.
* **Local `Prisma Studio`:** Serves a browser-based data browser for developer inspection without cloud accounts.
* **Missing native DB branching:** Lacks built-in copy-on-write branching unless paired with `Dolt`, `DoltgreSQL`, or snapshots.

```mermaid
flowchart LR
    Schema["schema.prisma (Apache-2.0)"] --> Cli["Prisma v7 CLI (Node.js / TS)"]
    Cli --> Client["Pure TS Query Compiler"]
    Cli --> Mig["SQL Migration Files"]
    Mig --> Db["PostgreSQL / SQLite / MySQL"]
    Cloud["mcp.prisma.io (Proprietary OAuth 2.1)"] -. "Excluded default" .-> Db
```

---

## Release Notes and Feature Evolution

* **Prisma ORM `v7` Rust-free pivot:** Removed the legacy native query-engine binary in favor of a pure `TypeScript`/`WASM` compiler for edge runtimes.
* **Hosted `mcp.prisma.io` split:** Deprecated/archived local `prisma/mcp` while moving official agent tooling to proprietary cloud `OAuth 2.1`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `CLI` **`Interop`** only; excludes `mcp.prisma.io` and archived `prisma/mcp` by default.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `schema.prisma` | Repo | Declarative table/relation schema | Versioned source artifact |
| `DATABASE_URL` / `DIRECT_URL` | Env var | Pooled vs. migration DSNs | Sealed in host proxy |
| `prisma migrate deploy` | CI cmd | Applies pending SQL headless | Gated by `AgentPolicyGate` |
| `prisma migrate reset` | CLI cmd | Destroys and rebuilds DB | Blocked without `Cedar` approve |
| `mcp.prisma.io` | Cloud URL | Proprietary OAuth 2.1 `MCP` | Disabled by default |

---

## Developer Workflow Analysis

1. **Validate schema locally:** Existing `TS` repos invoke pinned `prisma validate` out-of-process from `srx-verify`.
2. **Inspect SQL in Rust:** Read-only schema/query checks use Sharbh's native Rust `AST` parser and `READ ONLY` transactions.
3. **Test migrations on CoW branch:** `DbBranchProvider` pairs `prisma` migrations with optional `Dolt`/`DoltgreSQL` branches.
4. **Block destructive resets:** `Cedar` gates `migrate reset` and `db push --force-reset` behind explicit approval.
5. **Keep cloud `MCP` off:** `AirgapLocal` repos stay 100% offline with zero `Prisma Cloud` OAuth links.

---

## Empirical Metrics and Benchmarks

* **Query speedup (`v7`):** Official release notes cite up to `~3x` faster execution and smaller bundles after dropping the Rust binary layer (`Unmeasured` independently inside Sharbh).
* **CLI startup overhead:** `Node.js`/`npm` startup latency versus pure-Rust `sqlx` migration tooling stays `Unmeasured` inside Sharbh CI.
* **Migration safety gap:** Automated rollback for destructive `DDL` stays limited without external CoW database branching.

---

## Security Posture, CVEs, and User Pain Points

* **Hosted `MCP` OAuth custody:** Connecting `mcp.prisma.io` binds coding agents to `Prisma Cloud` OAuth 2.1 tokens and multi-tenant SaaS.
* **Archived local `MCP`:** Using unmaintained `prisma/mcp` leaves schema tooling without security patches.
* **`Node.js` supply-chain surface:** `Prisma` CLI and generators expand `npm` exposure outside Sharbh's `Cargo.lock`.
* **Destructive migration risk:** Unreviewed `migrate reset` or `db push --force-reset` wipes local or staging data unless gated by `Cedar`.
* **Missing native DB branching:** Schema tests lack built-in CoW branches without `Dolt`, `DoltgreSQL`, or snapshots.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v7` as of `2026-12-20`; destructive `DDL` and unmaintained `prisma/mcp` dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Popular `Apache-2.0` `schema.prisma` DSL; `v7` Rust-free `TS`/`WASM` compiler eases edge deploys; clean SQL migration history. |
| **Weaknesses** | Archived local `prisma/mcp`; proprietary `mcp.prisma.io` OAuth lock-in; `Node.js` runtime weight; no built-in DB branching. |
| **Opportunities** | Wrap pinned `prisma` CLI commands safely with `DbBranchProvider` (`Dolt`) and Rust `READ ONLY` SQL checks (`FF-DB-001`). |
| **Threats** | Agents running `migrate reset` destructively or leaning on unpatched archived `prisma/mcp`. |

### Strategic Takeaways

* **SO:** Invoke pinned `Apache-2.0` `prisma` CLI commands out-of-process behind `AgentPolicyGate` for `TS` repos (`FF-DB-001`).
* **WO:** Replace archived `prisma/mcp` and proprietary `mcp.prisma.io` with first-party Rust `AST` + `READ ONLY` guards (`ADR-0001`, `ADR-0002`).
* **ST:** Pair migrations with `DbBranchProvider` (`Dolt`/`DoltgreSQL`) and block destructive resets via `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Node.js`, `prisma/mcp`, or `mcp.prisma.io` inside Sharbh's `Apache-2.0` core (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Prisma v7` (`Apache-2.0` `Interop`) | `sqlx` (Pure Rust) | `mcp.prisma.io` (Cloud) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `MIT`/`Apache-2.0` (`$0`) | Proprietary SaaS OAuth | Open local-first |
| **Idle Footprint** | `Node.js` CLI on demand | Zero daemon (compile-time) | Cloud SaaS endpoint | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local SQLite/Postgres ok | Full offline | Blocked (cloud OAuth) | Local-first |
| **Migration Rollback** | Forward-only SQL diffs | Forward/down SQL files | Managed cloud only | CoW DB branches |
| **Sharbh Status** | Optional CLI `Interop` | Companion Rust dossier | Excluded by default | `READ ONLY` guard |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **TypeScript Dev** | Evolve `schema.prisma` safely. | Archived local `MCP` server. | Zero; keep existing schema. | Pinned CLI + Rust guard. |
| **Rust Backend Eng** | Avoid `Node.js` in core stacks. | `Prisma` targets JS/TS only. | Zero; use native `sqlx`. | Pure-Rust default path. |
| **Security Engineer** | Stop destructive agent resets. | `migrate reset` wipes datasets. | Low; `Cedar` deny rule. | CoW branch + approval. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `npx` pulls fake generator. | Lockfile pinning. | Require local pinned binary only. |
| **Tampering** | Agent runs `db push --force-reset`. | Manual flags. | Block destructive flags via `Cedar`. |
| **Repudiation** | Disputed schema migration run. | `_prisma_migrations` table. | Record migration hash in receipt. |
| **Information Disclosure** | `DATABASE_URL` leaks in agent env. | Env isolation options. | Seal DSN in host egress proxy. |
| **Denial of Service** | Unindexed migration locks prod DB. | Manual SQL review. | Test on `DbBranchProvider` first. |
| **Elevation of Privilege** | Archived `prisma/mcp` exploited. | Archived / excluded. | Never enable `prisma/mcp` default. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Destructive `migrate reset` run** | Critical | Medium | Lost local/staging data | `Cedar` CLI arg gate | Restore from CoW DB branch. |
| **Archived `prisma/mcp` unpatched bug** | High | Medium | Local tool exposure | Policy ban check | Use native Rust `READ ONLY` guard. |
| **Cloud `OAuth` outage blocks `MCP`** | Medium | Low | Lost cloud schema tools | HTTP error status | Use local `prisma validate` CLI. |
| **`DIRECT_URL` leaked in logs** | High | Medium | DB credential theft | Host proxy scrubber | Rotate creds; seal DSN off-guest. |
| **No rollback on failed prod `DDL`** | High | Medium | Broken schema state | CI dry-run check | Snapshot DB branch before deploy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | TypeScript and Node.js full-stack developers and serverless edge teams on `Cloudflare Workers`, `Vercel Edge`, `Deno`, and `Bun`. |
| **Positioning & Messaging** | Declarative `schema.prisma` data modeling and versioned SQL migrations (`Apache-2.0`, `7.10.1`) with a Rust-free pure-TS/WASM query compiler. |
| **Distribution & Acquisition Channels** | Massive GitHub reach (`47,830` stars on `prisma/orm`), npm package installs, official VS Code extension, `Prisma Studio`, and `prisma.io/docs`. |
| **Pricing, Packaging & Monetization** | Open-core model: `$0` `Apache-2.0` ORM CLI and local `Prisma Studio` funnel into proprietary `Prisma Cloud` and OAuth 2.1 `mcp.prisma.io` (`Undisclosed` commercial tiers). |
| **Sales Motion & Adoption Loop** | Developer-led `schema.prisma` init and typed client generation create high codebase lock-in; cloud Postgres provisioning and hosted MCP target team expansion. |
| **Ecosystem, Partnerships & Moats** | Edge runtime portability after `v7` dropped the native Rust binary, deep TypeScript IDE ergonomics, and `_prisma_migrations` checksums form its moat. |
| **Retention, Expansion & Risks** | Archived unmaintained local `prisma/mcp`, proprietary `mcp.prisma.io` cloud OAuth dependency, and lack of native DB branching open gaps for CoW tools. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Run pinned `Apache-2.0` `prisma` CLI commands (`validate`, `migrate deploy`) strictly out-of-process behind `AgentPolicyGate` for existing TypeScript repos (`ADR-0001`, `ADR-0004`, `FF-DB-001`).
* **Zero-lock-in path:** Pair `Prisma` migrations with `DbBranchProvider` (`Dolt`/`DoltgreSQL`), native Rust `AST` + `READ ONLY` SQL guards, and `Cedar` blocks on `migrate reset` (`ADR-0002`, `ADR-0005`, `ADR-0007`).
* **Boundary messaging:** Exclude archived `prisma/mcp` and proprietary `mcp.prisma.io` OAuth by default so local `AirgapLocal` workflows keep zero `Node.js` or cloud lock-in inside Sharbh's `Apache-2.0` core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Widely adopted declarative `schema.prisma` modeling and SQL migration history across `TypeScript` repos under `Apache-2.0`.
* `Prisma v7` removes native binary packaging headaches across edge runtimes and serverless hosts.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process CLI `Interop` only:** For existing `TypeScript` repos, Sharbh calls pinned `Apache-2.0` `prisma` commands out-of-process behind explicit CLI boundaries and `AgentPolicyGate` (`ADR-0001`, `ADR-0004`, `FF-DB-001`).
* **Native Rust read-only SQL inspection:** Replaces archived `prisma/mcp` and proprietary `mcp.prisma.io` with first-party Rust `AST` checks plus `READ ONLY` transaction guards (`ADR-0002`, `ADR-0007`).
* **Pluggable `DbBranchProvider`:** Pairs `Prisma` migrations with optional `Dolt`/`DoltgreSQL` CoW branches and `sqlx` workflows inside `srx-verify` (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never enable or bundle proprietary `https://mcp.prisma.io/mcp` or archived `prisma/mcp` by default.
* Never require cloud `OAuth` accounts to validate or inspect local project schemas.
* Never embed `Node.js` or `Prisma` CLI inside Sharbh's core `MIT` runtime.

---

## Primary Sources

* [prisma/orm Repository (`Apache-2.0`)](https://github.com/prisma/orm)
* [Prisma ORM Documentation](https://www.prisma.io/docs)
* [Prisma Blog: Rust-Free Prisma ORM v7](https://www.prisma.io/blog)
* [InfoQ: Prisma 7 TypeScript Architecture](https://www.infoq.com)

---

## Cross-References

* [SQLx Dossier](../sqlx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
