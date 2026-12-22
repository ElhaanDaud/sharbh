# Drizzle (`drizzle-team/drizzle-orm`)

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [drizzle-team/drizzle-orm](https://github.com/drizzle-team/drizzle-orm) | [Drizzle Docs](https://orm.drizzle.team/docs/overview)
* **Access & License:** `drizzle-orm` **Apache-2.0**; `drizzle-kit` listed as **MIT** on npm (historical issues flagged source-availability discrepancies; verify repo openness per release); **Drizzle Studio / Drizzle Gateway** **closed-source proprietary** (commercial license required for embedded/remote/B2B hosting)
* **Language / Stack:** **TypeScript / JavaScript** (`drizzle-team/drizzle-orm`, v1.0 release candidates introducing Relational Queries v2 `defineRelations()` following the team joining PlanetScale)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Drizzle**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `drizzle-team/drizzle-orm` | SPDX `Apache-2.0` | release `0.45.4` | stars `36,631` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `drizzle-kit` runs migration `generate`, `migrate`, `push`, and `pull` commands. |
| **TUI** | None | CLI prompts only; visual views use browser `Drizzle Studio`. |
| **Desktop GUI** | None | No native desktop DB client ships. |
| **IDE** | Indirect | Pure `TypeScript` schemas get native `TS` `LSP` completion and diagnostics. |
| **Web** | Partial | Closed-source `Drizzle Studio` serves a local browser table/query viewer. |
| **Mobile** | None | Backend/data-layer library only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Drizzle `v1.0` path (`2025-2026`):** Release candidates add Relational Queries `v2` (`defineRelations()`) and edge driver codecs after joining `PlanetScale`.
* **Zero-binary `SQL`-first build:** Compiles `TS` builders straight to `SQL` strings with no native Rust/C query engine for `Workers`, `Deno`, `Bun`, or `Vercel Edge`.
* **Proprietary `Studio`/`Gateway` split:** Local dev `Studio` stays free; remote, embedded, or B2B hosted `Studio`/`Gateway` needs commercial terms.
* **`drizzle-kit` openness note:** Historical issues questioned full in-repo source openness despite `MIT` `npm` tags; verify digests per release.

---

## Core Concepts and Technical Mechanisms

`Drizzle` (`0.45.4`, `Apache-2.0` ORM) is a zero-binary `SQL`-first `TypeScript` ORM paired with `drizzle-kit` CLI migrations and proprietary `Drizzle Studio`/`Gateway`.

* **`TypeScript`-as-schema:** Defines `pgTable`, `mysqlTable`, and `sqliteTable` tables in typed `TS` modules checked directly by the `TS` `LSP`.
* **Transparent `SQL`-first builder:** Mirrors native `select()`, `insert()`, `update()`, joins, and `CTE`s to avoid hidden `N+1` ORM queries.
* **Declarative diff migrations:** `drizzle-kit generate` and `drizzle-kit migrate` emit inspectable `SQL` files for `Git` review.
* **Relational Queries `v2`:** `defineRelations()` unifies nested relation fetches with type-safe joins and lean runtime code.
* **Multi-driver edge support:** Targets `libsql`, `neon-http`, `planetscale-serverless`, `better-sqlite3`, and `postgres.js` cleanly.
* **Zero native engine binary:** Cuts bundle size and edge cold-start lag versus legacy `Prisma v6`.
* **Destructive `drizzle-kit push`:** Applies schema diffs straight to live DBs—dangerous without `Cedar` gating or CoW DB branches.
* **Raw `SQL` escape hatch (`sql.raw()`):** Bypasses parameterized queries unless flagged by static `ast-grep-core` rules.
* **Closed `Studio`/`Gateway`:** Proprietary local/hosted UI components stay excluded from `MIT` Sharbh packages.
* **`drizzle-kit` audit caveat:** Pin verified `npm` digests and check source availability before CI use.

```mermaid
flowchart LR
    Schema["TypeScript Schema Modules (Apache-2.0)"] --> Orm["drizzle-orm (SQL-First Builder)"]
    Schema --> Kit["drizzle-kit CLI (generate / migrate / push)"]
    Orm --> Db["PostgreSQL / SQLite / MySQL / Edge"]
    Kit --> Mig["Versioned SQL Migrations"]
    Mig --> Db
    Studio["Drizzle Studio / Gateway (Proprietary)"] -. "Excluded default" .-> Db
```

---

## Release Notes and Feature Evolution

* **`v1.0` RCs & `PlanetScale` transition:** Introduced `defineRelations()` (`Relational Queries v2`) and updated serverless drivers.
* **`0.45.4` (`36,610` stars, pushed `2026-12-18`):** Active `Apache-2.0` release across `PostgreSQL`, `MySQL`, `SQLite`, and edge drivers.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `CLI` **`Interop`** only; `Studio`/`Gateway` excluded.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `drizzle-kit generate` | CLI cmd | Emits `Git`-tracked `SQL` files | Preferred over direct `push` |
| `drizzle-kit push` | CLI cmd | Direct live schema mutation | Blocked without `Cedar` approve |
| `sql.raw()` | ORM API | Raw unparameterized `SQL` string | Flagged in `VerifyLane 0` |
| `Drizzle Studio` / `Gateway` | UI/server | Proprietary commercial terms | Excluded from `MIT` core |
| `npm` digest pin | SBOM | Verifies `drizzle-kit` package | Checked per release |

---

## Developer Workflow Analysis

1. **Generate `SQL` migrations:** Existing `TS` repos run pinned `drizzle-kit generate` out-of-process behind `AgentPolicyGate`.
2. **Test on CoW DB branch:** `DbBranchProvider` (`Dolt`/`DoltgreSQL`) isolates agent migrations off shared databases.
3. **Scan `sql.raw()` locally:** `<200 ms` `VerifyLane 0` `ast-grep-core` rules flag unsafe raw `SQL` interpolation.
4. **Gate `drizzle-kit push`:** `Cedar` blocks unreviewed destructive pushes against production or unbranched DBs.
5. **Inspect read-only in Rust:** Sharbh uses native Rust `AST` guards and `READ ONLY` transactions instead of proprietary `Studio`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `36,610` GitHub stars (`drizzle-team/drizzle-orm`, release `0.45.4`, pushed `2026-12-18`).
* **Edge cold-start advantage:** Zero native engine binary shrinks bundle size and cold start versus legacy `Prisma v6` (`Unmeasured` inside Sharbh CI).
* **Migration diff accuracy:** Drift rates on complex `PostgreSQL` enums/indexes stay `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary `Studio`/`Gateway`:** Closed components cannot be embedded or redistributed inside `MIT` Sharbh packages.
* **`drizzle-kit` openness nuance:** Historical source-availability concerns require verified `npm` digest pinning per release.
* **Destructive `push` risk:** Running `drizzle-kit push` against shared DBs drops columns/data without `Cedar` gates and CoW branches.
* **`SQL` injection via `sql.raw()`:** Raw interpolation bypasses parameters unless caught by `ast-grep-core`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `0.45.4` as of `2026-12-20`; `sql.raw()` and destructive `push` dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge `Apache-2.0` adoption (`36,610` stars, `0.45.4`); zero-binary `SQL`-first edge speed; clean `TS` `LSP` schemas; no cloud OAuth. |
| **Weaknesses** | Proprietary `Studio`/`Gateway`; `drizzle-kit` openness history; no built-in DB branching; `TS`/`JS`-only scope. |
| **Opportunities** | Wrap pinned `drizzle-kit` safely with `DbBranchProvider` (`Dolt`) and `<200 ms` `ast-grep-core` `sql.raw()` lints (`FF-DB-001`). |
| **Threats** | Agents running destructive `push` on shared DBs or introducing `sql.raw()` injection bugs. |

### Strategic Takeaways

* **SO:** Run pinned `drizzle-kit` out-of-process behind `AgentPolicyGate` for existing `TS` repos (`FF-DB-001`).
* **WO:** Pair migrations with `DbBranchProvider` (`Dolt`/`DoltgreSQL`) and Rust `READ ONLY` SQL inspection (`ADR-0001`, `ADR-0002`, `ADR-0007`).
* **ST:** Flag `sql.raw()` automatically in `<200 ms` `VerifyLane 0` `ast-grep-core` scans and gate `push` via `Cedar` (`ADR-0004`, `ADR-0005`).
* **WT:** Never embed closed-source `Drizzle Studio`/`Gateway` inside Sharbh's `MIT` installer (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Drizzle` (`Apache-2.0` `Interop`) | `Prisma v7` (`Apache-2.0`) | `sqlx` (`MIT`/`Apache-2.0`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`Studio` paid) | `Apache-2.0` (`mcp.prisma.io` paid) | Permissive OSS (`$0`) | Clean OSS core |
| **Idle Footprint** | Zero-binary `TS` library | `Node.js` CLI / `TS` compiler | Zero daemon (compile-time) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full local DB support | Full local DB support | Full `AirgapLocal` | Local-first |
| **SQL Safety** | `sql.raw()` escape hatch | Typed client / `$queryRawUnsafe` | Compile-time checked `SQL` | Static lint gate |
| **Sharbh Status** | Optional CLI `Interop` | Companion CLI `Interop` | Companion Rust path | `ast-grep` guarded |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Edge TS Developer** | Ship tiny `SQL`-first bundles. | Heavy ORM binaries hurt cold start. | Zero; keep `drizzle-orm`. | Pinned CLI `Interop`. |
| **Security Engineer** | Catch `sql.raw()` and bad `push`. | Raw string escapes slip review. | Low; `<200 ms` AST rule. | `VerifyLane 0` + `Cedar`. |
| **Rust Backend Eng** | Stay pure-Rust with no `Node.js`. | `Drizzle` is `JS`/`TS`-only. | Zero; use `sqlx`. | Native Rust default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered `drizzle-kit` `npm` build. | Digest pinning in lockfile. | Audit package source per release. |
| **Tampering** | Agent runs `drizzle-kit push` live. | CoW branch workflow. | Gate `push` via `Cedar` approval. |
| **Repudiation** | Disputed generated `SQL` change. | `Git`-tracked `.sql` files. | Log migration hash in receipt. |
| **Information Disclosure** | DB URL exposed to worker env. | Host secret isolation. | Seal DSN in host egress proxy. |
| **Denial of Service** | Unindexed query hits edge DB. | Transparent `SQL` builder. | Inspect plans on `DbBranchProvider`. |
| **Elevation of Privilege** | `sql.raw()` enables `SQL` inject. | Static `ast-grep-core` rule. | Require parameterized bindings. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unreviewed `drizzle-kit push`** | Critical | Medium | Dropped columns/data | `Cedar` CLI arg gate | Restore from CoW DB branch. |
| **`sql.raw()` injection ships** | Critical | Medium | DB read/write compromise | `VerifyLane 0` `ast-grep` | Replace with parameterized query. |
| **`Studio`/`Gateway` bundled** | High | Low | Proprietary license breach | Packaging audit CI | Exclude closed UI from releases. |
| **`drizzle-kit` source discrepancy** | Medium | Medium | Audit/supply-chain gap | Digest/SBOM check | Pin verified `npm` tarballs. |
| **Complex PG enum diff error** | Low | Medium | Failed migration apply | Branch dry-run test | Edit generated `.sql` explicitly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets TypeScript and JavaScript full-stack engineers and edge-runtime teams on `Workers`, `Deno`, `Bun`, and `Vercel Edge`. |
| **Positioning & Messaging** | Positions `Drizzle` (`0.45.4`, `v1.0` RCs with `defineRelations()`) as a zero-binary `SQL`-first ORM that beats legacy `Prisma v6` on edge bundle size. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`drizzle-team/drizzle-orm`, `36,631` stars), `npm` (`drizzle-orm`, `drizzle-kit`), `orm.drizzle.team/docs/overview`, and `PlanetScale` ecosystem channels. |
| **Pricing, Packaging & Monetization** | Uses a split model: `Apache-2.0` `drizzle-orm` and free local `Drizzle Studio`, plus paid commercial terms for remote, embedded, or B2B `Studio`/`Gateway`; exact fees stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Wins developers bottom-up via `TS` `LSP` schemas (`pgTable`, `mysqlTable`, `sqliteTable`) and `drizzle-kit generate`, then upsells `Studio`/`Gateway` to B2B teams. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via the `PlanetScale` acquisition tie-in, edge drivers (`libsql`, `neon-http`, `postgres.js`), and proprietary `Drizzle Studio` tooling. |
| **Retention, Expansion & Risks** | Risks friction over `drizzle-kit` source-openness history, closed `Studio`/`Gateway` license walls, destructive `drizzle-kit push`, and `sql.raw()` injection bugs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Support `TS` repos on `Drizzle` via pinned out-of-process `drizzle-kit` calls gated by `srx-sandbox` `AgentPolicyGate` (`ADR-0001`, `ADR-0004`, `FF-DB-001`), and keep `Drizzle Studio`/`Gateway` excluded.
* **Zero-lock-in land-and-expand path:** Route `drizzle-kit generate` runs onto `DbBranchProvider` (`Dolt`/`DoltgreSQL`), and flag `sql.raw()` in `<200 ms` `VerifyLane 0` `ast-grep-core` scans. Inspect data via Rust `READ ONLY` queries or `sqlx` (`ADR-0002`, `ADR-0005`, `ADR-0007`).
* **Boundary messaging:** Keep `drizzle-kit` optional and digest-pinned while `Cedar` blocks unreviewed `drizzle-kit push` mutations against shared or production databases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Lightweight zero-binary `SQL`-first `TypeScript` ergonomics (`Apache-2.0`) suited to serverless and edge stacks.
* Clean inspectable `SQL` migrations without proprietary cloud `OAuth` requirements.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process CLI `Interop` only:** For `TS` repos on `Drizzle`, runs pinned `drizzle-kit` behind explicit CLI boundaries and `srx-sandbox` `AgentPolicyGate` (`ADR-0001`, `ADR-0004`, `FF-DB-001`).
* **Native Rust `SQL` inspection and `sqlx`:** Replaces proprietary `Drizzle Studio` with read-only Rust `AST` guards and `READ ONLY` transactions paired with `DbBranchProvider` (`Dolt`/`DoltgreSQL`) (`ADR-0002`, `ADR-0003`, `ADR-0007`).
* **Static `sql.raw()` guardrails:** Catches unsafe raw `SQL` interpolation in `<200 ms` `VerifyLane 0` `ast-grep-core` scans (`ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed closed-source `Drizzle Studio`/`Gateway` binaries inside Sharbh's `MIT` installer.
* Never run unreviewed `drizzle-kit push` against production or unbranched databases.
* Never treat `sql.raw()` as safe without parameterized `AST` checks.

---

## Primary Sources

* [drizzle-team/drizzle-orm Repository (`Apache-2.0`)](https://github.com/drizzle-team/drizzle-orm)
* [Drizzle ORM Documentation](https://orm.drizzle.team/docs/overview)
* [Prisma Dossier](../prisma/README.md)
* [SQLx Dossier](../sqlx/README.md)

---

## Cross-References

* [Prisma Dossier](../prisma/README.md)
* [SQLx Dossier](../sqlx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
