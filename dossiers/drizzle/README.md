# Drizzle (`drizzle-team/drizzle-orm`)

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [drizzle-team/drizzle-orm](https://github.com/drizzle-team/drizzle-orm) | [Drizzle Docs](https://orm.drizzle.team/docs/overview)
* **Access & License:** `drizzle-orm` **Apache-2.0**; `drizzle-kit` listed as **MIT** on npm (historical issues flagged source-availability discrepancies; verify repo openness per release); **Drizzle Studio / Drizzle Gateway** **closed-source proprietary** (commercial license required for embedded/remote/B2B hosting)
* **Language / Stack:** **TypeScript / JavaScript** (`drizzle-team/drizzle-orm`, v1.0 release candidates introducing Relational Queries v2 `defineRelations()` following the team joining PlanetScale)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Drizzle**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `drizzle-team/drizzle-orm` | SPDX `Apache-2.0` | release `0.45.4` | stars `36,610` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `drizzle-kit` handles migration generation (`generate`), execution (`migrate`), pushes (`push`), and introspection (`pull`). |
| **TUI** | None | CLI prompts only; visual inspection moves to browser-based Drizzle Studio. |
| **Desktop GUI** | None | No native desktop database client ships. |
| **IDE** | Indirect | Pure TypeScript schema definitions use native TS LSP autocompletion and diagnostics. |
| **Web** | Partial | Closed-source Drizzle Studio serves a local browser table/query viewer. |
| **Mobile** | None | Backend/data-layer library only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Drizzle v1.0 progression (`2025-2026`):** Release candidates roll out Relational Queries v2 (`defineRelations()`), updated driver codecs, and stronger serverless cold-start ergonomics after the core team joined PlanetScale.
* **Zero-binary SQL-first design:** Compiles TS builders directly to SQL strings without bundling native Rust/C query engines, easing Cloudflare Workers, Deno, Bun, and Vercel Edge deploys.
* **Proprietary Studio/Gateway split:** Local dev use of Drizzle Studio stays free, while remote, embedded, or B2B hosted Studio/Gateway deployments require commercial licensing.
* **`drizzle-kit` openness caveat:** Historical GitHub issues questioned complete in-repo source openness for `drizzle-kit` despite `MIT` npm metadata; confirm exact package contents before CI pinning.

---

## Core Concepts and Technical Mechanisms

* **TypeScript-as-schema:** Defines PostgreSQL (`pgTable`), MySQL (`mysqlTable`), and SQLite (`sqliteTable`) tables directly in typed TS modules so IDE LSP checks catch column mismatches at compile time without a separate DSL step.
* **Transparent SQL-first query builder:** Mirrors native SQL joins, CTEs, and transactions closely (`select()`, `insert()`, `update()`) to avoid ORM magic and hidden N+1 query explosions.
* **Declarative diff migrations (`drizzle-kit`):** Snapshots schema states and emits inspectable SQL migration files compatible with standard Git review (`drizzle-kit generate`, `drizzle-kit migrate`).
* **Relational Queries v2 (`defineRelations`):** Unifies nested relation fetches with type-safe joins without generating bloated intermediate runtime wrappers.
* **Multi-driver edge support:** Targets `libsql`, `neon-http`, `planetscale-serverless`, `better-sqlite3`, and `postgres.js` natively with minimal bundle overhead.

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

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `36,610` GitHub stars (`drizzle-team/drizzle-orm`, release `0.45.4`, pushed `2026-12-18`).
* **Edge cold-start advantage:** Zero native engine binary reduces bundle weight and cold-start overhead relative to legacy Prisma v6 (`Unmeasured` independently inside Sharbh CI).
* **Migration diff accuracy:** Exact drift rates on complex PostgreSQL enums/indexes remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary Studio/Gateway boundary:** Closed-source local/hosted UI components cannot be embedded or redistributed inside `MIT` Sharbh packages.
* **`drizzle-kit` license-audit nuance:** Historical source-availability concerns mean automated SBOM pipelines should pin verified npm digests and confirm licenses per release.
* **Destructive `push` risk:** Running `drizzle-kit push` directly against shared databases can drop columns or data without explicit `Cedar` policy gating and CoW DB branches.
* **SQL injection via `sql.raw()`:** Escape-hatch raw string interpolation bypasses parameterized queries unless flagged by static `ast-grep-core` rules.

---

## Architectural Trade-offs and Limitations

* **Node.js/TS runtime scope:** External CLI tooling sits outside Sharbh's zero-dependency Rust core.
* **No built-in CoW database branching:** Relies on external `Dolt`, `DoltgreSQL`, `Neon`, or `Supabase` branches for safe agent migration sandboxing.
* **JS/TS-only ecosystem:** Inapplicable to Rust (`sqlx`), Go, or Python backends.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Lightweight zero-binary SQL-first TypeScript ergonomics (`Apache-2.0`) ideal for serverless and edge stacks.
* Clean inspectable SQL migrations without proprietary cloud OAuth requirements.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process CLI `Interop` only:** For TypeScript repos using Drizzle, Sharbh invokes pinned `drizzle-kit` commands behind explicit CLI boundaries and `AgentPolicyGate` (`ADR-0001`, `ADR-0004`, `FF-DB-001`).
* **Native Rust SQL inspection + `sqlx`:** Replaces proprietary Drizzle Studio with read-only Rust AST SQL guards and `READ ONLY` transactions, pairing with `DbBranchProvider` (`Dolt`/`DoltgreSQL`) for safe agent rollback (`ADR-0002`, `ADR-0003`, `ADR-0007`).
* **Static `sql.raw()` guardrails:** Catches unsafe raw SQL interpolation automatically during `<200 ms` `VerifyLane 0` `ast-grep-core` scans (`ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed closed-source Drizzle Studio/Gateway binaries inside Sharbh's `MIT` installer.
* Never run unreviewed `drizzle-kit push` against production or unbranched databases.
* Never assume `sql.raw()` usage is safe without parameterized AST checks.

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
