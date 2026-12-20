# Supabase MCP

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [supabase/mcp](https://github.com/supabase/mcp)
* **Access & License:** **`Apache-2.0`** (`supabase/mcp`, `supabase/supabase`; Supabase Cloud SaaS and hosted remote endpoint `https://mcp.supabase.com/mcp` are separate commercial services)
* **Language / Stack:** **TypeScript / Node.js** (`@supabase/mcp-server-supabase`); local CLI stack orchestrates Docker containers (`PostgreSQL`, `PostgREST`, `GoTrue`, `Realtime`, `Storage API`, `Studio`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Supabase MCP** (`supabase/mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `supabase/mcp` | SPDX `Apache-2.0` | release `mcp-server-supabase-v0.22.0` | stars `3,065` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Supabase MCP bridges coding agents to Supabase projects over the Model Context Protocol (`MCP`), providing schema inspection, SQL queries, migrations, docs lookup, log debugging, and database branching.

* **Remote HTTP MCP transport:** Hosts a first-party remote endpoint at `https://mcp.supabase.com/mcp` alongside local CLI execution (`http://localhost:54321/mcp`) and `npx` stdio mode.
* **Dynamic OAuth client registration:** Defaults interactive tools to browser-based OAuth flows instead of static Personal Access Tokens (`PATs`), reserving PATs for CI/CD.
* **Feature-group allowlisting (`features`):** Restricts exposed tools via query parameters (e.g., `?features=docs,database,development,branching`) to shrink prompt bloat and blast radius.
* **Read-only enforcement (`read_only=true`):** Enforces read-only access via URL parameter or SDK option (`readOnly: true`) at the server and Postgres role boundary.
* **Database tool group (`database`):** Lists tables, inspects schemas, executes SQL queries, and applies migrations with confirmation gates for destructive operations.
* **Debugging & development groups:** `debugging` exposes read-only logs and performance/security advisors; `development` generates live TypeScript types and returns URLs/anon keys.
* **Isolated database branching (`branching`):** Exposes `list_branches`, `create_branch`, `merge_branch`, `reset_branch`, and `delete_branch` for testing migrations off production.
* **Opt-in Edge Functions & Storage:** `functions` deploys Edge Functions and inspects secrets; `storage` stays off by default for least-privilege safety.
* **Account & docs groups:** `account` lists/pauses/restores projects; `docs` and `notebooks` serve live documentation and scratchpads.
* **Cross-client compatibility:** Connects directly to Claude Code, Cursor, Windsurf, and VS Code Copilot via standard `.mcp.json` or `.cursor/mcp.json` entries.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Supported | Local `npx @supabase/mcp-server-supabase` stdio wrapper plus Supabase CLI (`localhost:54321/mcp`). |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP client target | Plugs into Cursor, Windsurf, Claude Code, and VS Code Copilot via MCP JSON config. |
| Web | Hosted remote MCP | Managed endpoint (`https://mcp.supabase.com/mcp`) and Supabase Studio Dashboard. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **URL query flags:** `?read_only=true`, `?project_ref=<ref>`, and `?features=docs,database,development,branching` scope remote HTTP sessions cleanly.
* **CLI flags (`npx`):** `--access-token <pat>`, `--read-only`, `--project-ref`, and `--features` configure headless stdio runs.
* **Local endpoint:** Supabase CLI exposes a container-backed local MCP server at `http://localhost:54321/mcp` alongside Docker services.

---

## Architecture

```mermaid
flowchart LR
    Agent["Sharbh Optional MCP Interop"] --> Gate["AgentPolicyGate + Cedar Policy"]
    Gate --> Proxy["Host Egress Proxy (Sealed Token)"]
    Proxy --> Remote["https://mcp.supabase.com/mcp (?read_only=true)"]
    Proxy --> Local["Local CLI / npx @supabase/mcp-server-supabase"]
    Remote --> Branch["Supabase Cloud Branching & Advisors"]
    Local --> Docker["Docker: Postgres / PostgREST / GoTrue / Studio"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `mcp-server-supabase-v0.22.0` carries `3,065` GitHub stars with active commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes no stdio cold-start latency, container idle-RSS, or token-count benchmarks per feature group (`unmeasured` tool-schema overhead).
* **Local stack footprint:** Running local Supabase requires orchestrating `6` distinct container services (`PostgreSQL`, `PostgREST`, `GoTrue`, `Realtime`, `Storage API`, `Studio`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Production mutation hazard:** Supabase warns directly against connecting MCP servers to production databases because prompt injection can drive destructive SQL if `read_only=true` is omitted.
* **Heavy local Docker tax:** Full local emulation demands Docker Desktop or OrbStack running 6 backend containers.
* **Cloud-bound branching:** `create_branch`, `merge_branch`, and `reset_branch` depend on Supabase Cloud plans; offline local-only branching parity remains unverified.
* **Node.js out-of-process runtime:** Local stdio execution relies on Node.js / `npx` downloads outside Sharbh's single Rust binary.
* **Unbounded tool surface if unscoped:** Omitting `?features=...` exposes account lifecycle, function deployment, and mutation tools unnecessarily.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` server showcasing practical `read_only=true` Postgres role enforcement, explicit `features` allowlisting, and OAuth dynamic registration.
* First-class database branching hooks reduce migration mistakes against shared schemas.

### How Sharbh Outperforms or Uses It

* **Verdict: `Interop` (optional out-of-process target):** For Supabase repos, Sharbh connects to pinned `@supabase/mcp-server-supabase` (or user-global remote URL) behind `AgentPolicyGate`, `Cedar` policy, and the host egress proxy—defaulting to `read_only=true` and minimal `features`.
* **Zero Docker tax locally:** Non-Supabase workspaces run zero Node.js or Docker stacks, using embedded SQLite/DuckDB locally and optional offline `Dolt` branching behind `DbBranchProvider`.
* **Sealed credentials:** Supabase Management API tokens inject solely inside the host egress proxy and never enter agent worker environment variables.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Docker Desktop/OrbStack or cloud accounts for baseline local ADE workflows.
* Enabling mutating database, Edge Function, or `storage` MCP tools by default when read-only scoping suffices.
* Passing raw `PAT` tokens into agent subprocess environments.

---

## Primary Sources

* [supabase/mcp GitHub repository](https://github.com/supabase/mcp)
* [Supabase MCP official documentation](https://supabase.com/docs/guides/getting-started/mcp)
* [Supabase MCP security and read-only guide](https://supabase.com/docs/guides/getting-started/mcp#security-risks)
* [Supabase Database Branching documentation](https://supabase.com/docs/guides/deployment/branching)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
