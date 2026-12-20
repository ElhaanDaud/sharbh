# Prisma

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [prisma/prisma](https://github.com/prisma/prisma) | [Prisma Docs](https://www.prisma.io/docs)
* **Access & License:** Core ORM (`prisma/prisma`) **Apache-2.0**; archived local MCP (`prisma/mcp`) unmaintained; official remote MCP (`https://mcp.prisma.io/mcp`) **Proprietary** hosted cloud service (Prisma Cloud ToS, OAuth 2.1)
* **Language / Stack:** **TypeScript / Node.js** (Prisma ORM v7 removed the bundled Rust query engine binary in favor of a pure TypeScript/WASM query compiler)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prisma**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prisma/prisma` (`Apache-2.0`, v7 Rust-free TS engine) | remote MCP `mcp.prisma.io` (`Proprietary`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `prisma` CLI handles schema validation, formatting, migration diffs, generation, and seeding. |
| **TUI** | None | Interactive prompts exist for init/migrate; no full-screen terminal UI ships. |
| **Desktop GUI** | None | Visual browsing runs inside browser-based Prisma Studio. |
| **IDE** | Full | Official VS Code extension provides schema syntax highlighting, diagnostics, and formatting. |
| **Web** | Full | Prisma Studio (local web viewer) plus Prisma Cloud Console and hosted `mcp.prisma.io`. |
| **Mobile** | None | Backend/data-layer toolkit only. |
| **Tablet** | None | Same web-only console access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Prisma 7 Rust-free pivot:** Replaced the legacy Rust query-engine binary with a native TypeScript query compiler, cutting serialization overhead and easing Cloudflare Workers, Vercel Edge, Deno, and Bun deployment.
* **MCP architecture split:** Local open-source `prisma/mcp` (`npx prisma mcp`) is archived/unmaintained; active agent tooling redirects to hosted `https://mcp.prisma.io/mcp` (Prisma Cloud OAuth 2.1).
* **Database URL controls:** Reads `DATABASE_URL` and `DIRECT_URL` environment variables for pooled versus migration connections.
* **Non-interactive CI flags:** `prisma migrate deploy` and `prisma validate` support headless verification without TTY prompts.

---

## Core Concepts and Technical Mechanisms

* **Declarative schema DSL (`schema.prisma`):** Defines relational tables, indexes, relations, and enums in one versioned file generating typed clients and SQL migrations.
* **TypeScript query compiler (v7):** Eliminates cross-language JSON/FFI boundaries between Node.js app code and a separate native Rust engine binary.
* **Versioned SQL migrations:** Computes deterministic forward DDL diffs and tracks applied checksums in `_prisma_migrations`.
* **Hosted cloud MCP (`mcp.prisma.io`):** Exposes schema inspection, Postgres provisioning, compute, and storage management over OAuth 2.1.

```mermaid
flowchart LR
    Schema["schema.prisma (Apache-2.0)"] --> Cli["Prisma v7 CLI (Node.js / TS)"]
    Cli --> Client["Pure TS Query Compiler"]
    Cli --> Mig["SQL Migration Files"]
    Mig --> Db["PostgreSQL / SQLite / MySQL"]
    Cloud["mcp.prisma.io (Proprietary OAuth 2.1)"] -. "Excluded default" .-> Db
```

---

## Empirical Metrics and Benchmarks

* **Query execution speedup (v7):** Official release reporting cites up to `~3x` faster query execution and sharply smaller bundle sizes after removing the Rust binary serialization layer (`Unmeasured` independently inside Sharbh harnesses).
* **CLI startup overhead:** Node.js/npm startup latency versus pure-Rust `sqlx` migration tooling remains `Unmeasured` inside Sharbh CI.
* **Migration safety coverage:** Automated rollback coverage for destructive DDL remains limited without external CoW database branching.

---

## Security Posture, CVEs, and User Pain Points

* **Hosted MCP OAuth custody:** Connecting `mcp.prisma.io` binds coding agents to Prisma Cloud OAuth 2.1 credentials and multi-tenant SaaS endpoints.
* **Archived local MCP server:** Relying on unmaintained `prisma/mcp` leaves schema-inspection tooling without security fixes.
* **Node.js supply-chain surface:** Pulling the Prisma CLI and generator plugins expands npm dependency exposure outside Sharbh's `Cargo.lock`.
* **Destructive migration risk:** Unreviewed `migrate reset` or `db push --force-reset` commands destroy local or staging datasets unless gated by `Cedar` policies.
* **Missing native DB branching:** Local schema tests lack built-in copy-on-write branching unless paired with `Dolt`, `DoltgreSQL`, or container snapshots.

---

## Architectural Trade-offs and Limitations

* **Node.js runtime requirement:** External TypeScript CLI cannot embed inside Sharbh's zero-dependency `MIT` Rust binary.
* **Cloud MCP lock-in:** Active official MCP services require Prisma Cloud accounts incompatible with `Airgap-Local` repositories.
* **Single-language ORM bias:** Targets JS/TS projects rather than Rust (`sqlx`), Go, or polyglot systems repos.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Widely adopted declarative `schema.prisma` modeling and SQL migration history across TypeScript repositories under `Apache-2.0`.
* Prisma v7 removes native binary packaging headaches across edge runtimes and serverless hosts.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process CLI `Interop` only:** For existing TypeScript repos, Sharbh invokes pinned `Apache-2.0` `prisma` commands out-of-process behind explicit CLI boundaries and `AgentPolicyGate` (`ADR-0001`, `ADR-0004`, `FF-DB-001`).
* **Native Rust read-only SQL inspection:** Replaces archived `prisma/mcp` and proprietary `mcp.prisma.io` with first-party Rust AST checks plus `READ ONLY` transaction guards (`ADR-0002`, `ADR-0007`).
* **Pluggable `DbBranchProvider`:** Pairs Prisma migrations with optional `Dolt`/`DoltgreSQL` CoW branches and `sqlx` workflows inside `srx-verify` (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never enable or bundle proprietary `https://mcp.prisma.io/mcp` or archived `prisma/mcp` by default.
* Never require cloud OAuth accounts to validate or inspect local project schemas.
* Never embed Node.js or Prisma CLI inside Sharbh's core `MIT` runtime.

---

## Primary Sources

* [prisma/prisma Repository (`Apache-2.0`)](https://github.com/prisma/prisma)
* [Prisma ORM Documentation](https://www.prisma.io/docs)
* [Prisma Blog: Rust-Free Prisma ORM v7](https://www.prisma.io/blog)
* [InfoQ: Prisma 7 TypeScript Architecture](https://www.infoq.com)

---

## Cross-References

* [SQLx Dossier](../sqlx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
