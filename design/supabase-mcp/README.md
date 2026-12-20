# Supabase MCP

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **Apache-2.0** (`supabase/mcp`, `supabase/supabase`; *Supabase Cloud SaaS and hosted remote endpoint `https://mcp.supabase.com/mcp` are separate commercial services*)
* **Language / Stack:** TypeScript / Node.js (`@supabase/mcp-server-supabase`); local CLI stack runs Docker containers (PostgreSQL, PostgREST, GoTrue, Realtime, Storage API, Studio)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Supabase MCP** (`supabase/mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `supabase/mcp` | SPDX `Apache-2.0` | release `mcp-server-supabase-v0.22.0` | stars `3,065` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Supabase MCP gives coding agents structured database inspection, documentation lookup, and branch-management tools over Supabase projects.

* **Read-only and feature scoping:** Enforces `read_only=true` (via URL query parameter or `readOnly: true` SDK option at server/Postgres role level) and supports `features` allow-listing (e.g., `features=database,branching,docs`) to narrow the tool surface exposed to agents.
* **Branching workflow:** Exposes `create_branch`, `merge_branch`, and `reset_branch` for isolated schema and migration testing (Branching 2.0 via Git, Dashboard, Management API, or CLI).

---

## Architectural Trade-offs & Limitations

* **Docker dependency locally:** Running the local Supabase stack requires Docker (or OrbStack/Docker Desktop) to orchestrate PostgreSQL, PostgREST, GoTrue, Realtime, Storage API, and Studio containers.
* **Cloud API dependency for branching:** Hosted branching and remote MCP (`https://mcp.supabase.com/mcp`) rely on Supabase Cloud; offline, local-only branching without Supabase Cloud remains unverified.
* **Out-of-process TS runtime:** Runs `@supabase/mcp-server-supabase` on Node.js outside Sharbh's Rust binary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical `read_only=true` Postgres role enforcement and explicit `features` scoping reduce blast radius when agents inspect Supabase projects.
* Clean `Apache-2.0` licensing for both the MCP server and local core monorepo.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** For repositories targeting Supabase, Sharbh connects to pinned `@supabase/mcp-server-supabase` (or user-configured remote endpoint inside user-global trust-root config) strictly behind `AgentPolicyGate`, `Cedar` authorization, and the host egress proxy, defaulting to `read_only=true` and minimal `features`.
* **Daemon-free local defaults:** Solo non-Supabase workspaces pay zero Docker or Node.js tax; Sharbh uses embedded SQLite/DuckDB locally and supports optional offline Git-style branching via `Dolt`/`DoltgreSQL` behind `DbBranchProvider`.
* **Credential isolation:** Supabase Management API tokens remain injected solely by the host egress proxy rather than passed inside worker environment variables.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Docker Desktop/OrbStack or a Supabase Cloud account for local ADE operation.
* Never enables mutating database MCP tools by default when read-only scoping suffices.
* Keeps Supabase branch tools marked optional/cloud-dependent rather than claiming offline parity where unverified.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
