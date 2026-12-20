# Drizzle

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [drizzle-team/drizzle-orm](https://github.com/drizzle-team/drizzle-orm)
* **Access & License:** `drizzle-orm` **Apache-2.0**; `drizzle-kit` listed as **MIT** on npm *(historical GitHub issues noted source-availability discrepancies; full in-repo source openness remains unverified as of Dec 2026)*; **Drizzle Studio / Drizzle Gateway** **closed-source proprietary** *(local dev only; commercial license required for embedded/remote/B2B hosting)*
* **Language / Stack:** TypeScript / JavaScript (`drizzle-team/drizzle-orm`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Drizzle**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `drizzle-team/drizzle-orm` | SPDX `Apache-2.0` | release `0.45.4` | stars `36,610` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Drizzle defines relational schemas in TypeScript code and generates deterministic SQL migrations without shipping a separate query engine binary.

* **Code-first migration CLI:** `drizzle-kit` computes deterministic SQL diffs, pushes schemas, and introspects live databases into TypeScript schema definitions.
* **Open-core GUI split:** Visual browsing and gateway tools (Drizzle Studio / Drizzle Gateway) are proprietary closed-source binaries restricted from embedding or redistribution.

---

## Architectural Trade-offs & Limitations

* **Closed Studio GUI:** Drizzle Studio cannot be embedded inside an `MIT OR Apache-2.0` ADE.
* **Unverified `drizzle-kit` source completeness:** Historical community reports flag gaps between npm `MIT` metadata and full open-source code availability in-repo.
* **No official MCP server or local DB branching:** Lacks a verified first-party MCP server and native copy-on-write database branching.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Zero-engine-binary TypeScript schema definitions and plain SQL migration output integrate cleanly with Node.js/Bun repositories.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process CLI `Interop` only:** For TypeScript repos using Drizzle, Sharbh invokes pinned `drizzle-kit` out-of-process behind explicit CLI boundaries and `AgentPolicyGate`, treating closed-source Drizzle Studio/Gateway as excluded/disqualified.
* **Native local inspection UI:** Sharbh covers local schema browsing, analytical queries, and read-only SQL `EXPLAIN` inspection natively inside Rust (`srx-index` + `duckdb` + AST-guarded read-only SQL), eliminating any need to embed proprietary Drizzle Studio.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds or redistributes closed-source Drizzle Studio or Drizzle Gateway assets.
* Never bundles Node.js or unpinned `npx drizzle-kit` invocations inside core ADE workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
