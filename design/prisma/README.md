# Prisma

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** Core ORM (`prisma/orm` / `prisma/prisma`) **Apache-2.0**; local open-source MCP (`prisma/mcp`, formerly `npx prisma mcp`) **archived / unmaintained**; active official remote MCP (`https://mcp.prisma.io/mcp`) **Proprietary** hosted cloud service (Prisma Cloud ToS, OAuth 2.1)
* **Language / Stack:** TypeScript / Node.js *(Prisma 7 moved to a Rust-free client architecture)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prisma**

---

## Core Concepts & Technical Mechanisms

Prisma is a widely deployed TypeScript ORM providing declarative schemas (`schema.prisma`), versioned SQL migrations, and generated typed database clients.

* **ORM/CLI transition:** Prisma 7 removed the bundled Rust query engine binary in favor of a pure TypeScript/Node.js client architecture.
* **MCP split:** After archiving the local open-source `prisma/mcp` server, Prisma directed agent integrations toward its proprietary hosted MCP service (`https://mcp.prisma.io/mcp`), which manages Prisma Postgres, Compute, and Object Storage via Prisma Cloud OAuth 2.1.

---

## Architectural Trade-offs & Limitations

* **Closed remote MCP:** `mcp.prisma.io` requires cloud authentication and proprietary SaaS infrastructure, conflicting with offline zero-egress operation and `MIT OR Apache-2.0` licensing.
* **No native local DB branching:** Local schema testing lacks built-in copy-on-write database branching without pairing with external tools (`DoltgreSQL`, Docker snapshots).
* **Node.js runtime dependency:** Invoking the Prisma CLI requires Node.js outside Sharbh's Rust core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Declarative `schema.prisma` files and versioned SQL migrations remain common across existing TypeScript codebases and compile cleanly under `Apache-2.0`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process CLI `Interop` only:** For existing TypeScript repositories, Sharbh invokes the pinned `Apache-2.0` Prisma CLI out-of-process behind explicit CLI boundaries and `AgentPolicyGate`.
* **Proprietary remote MCP excluded:** `https://mcp.prisma.io/mcp` and archived `prisma/mcp` are never bundled, recommended, or enabled by default; read-only local SQL inspection runs natively in Rust (AST + `READ ONLY` transaction backstops) without cloud OAuth.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires a proprietary cloud account or OAuth 2.1 remote MCP endpoint to inspect or migrate local project schemas.
* Never bundles Node.js or Prisma CLI inside Sharbh's core `MIT OR Apache-2.0` binary.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
