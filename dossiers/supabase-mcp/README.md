# Supabase MCP

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [supabase/mcp](https://github.com/supabase/mcp)
* **Access & License:** **`Apache-2.0`** (`supabase/mcp`, `supabase/supabase`; Supabase Cloud SaaS and hosted remote endpoint `https://mcp.supabase.com/mcp` are separate commercial services)
* **Language / Stack:** **TypeScript / Node.js** (`@supabase/mcp-server-supabase`); local CLI stack orchestrates Docker containers (`PostgreSQL`, `PostgREST`, `GoTrue`, `Realtime`, `Storage API`, `Studio`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Supabase MCP** (`supabase/mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `supabase/mcp` | SPDX `Apache-2.0` | release `mcp-server-supabase-v0.22.0` | stars `3,069` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Local `npx @supabase/mcp-server-supabase` `stdio` wrapper plus `Supabase CLI` (`localhost:54321/mcp`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Indirect | Connects to `Cursor`, `Windsurf`, `Claude Code`, and `VS Code` via `MCP` `JSON` config. |
| **Web** | Full | Managed endpoint (`https://mcp.supabase.com/mcp`) and `Supabase Studio` dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **URL query flags:** `?read_only=true`, `?project_ref=<ref>`, and `?features=docs,database,development,branching` scope remote HTTP sessions cleanly.
* **CLI flags (`npx`):** `--access-token <pat>`, `--read-only`, `--project-ref`, and `--features` set up headless `stdio` runs.
* **Local endpoint:** `Supabase CLI` serves a container-backed local `MCP` endpoint at `http://localhost:54321/mcp`.
* **Production warning:** Upstream warns against connecting `MCP` to production databases without strict `read_only=true`.

---

## Core Concepts and Technical Mechanisms

`Supabase MCP` (`mcp-server-supabase-v0.22.0`, `Apache-2.0`) bridges coding agents to `Supabase` projects over `MCP` for schema inspection, `SQL`, migrations, logs, docs, and database branching.

* **Remote and local transports:** Hosts `https://mcp.supabase.com/mcp`, local `http://localhost:54321/mcp`, and `npx` `stdio` mode.
* **Dynamic `OAuth` flow:** Defaults interactive clients to browser `OAuth` instead of static `PAT`s (reserved for CI/CD).
* **Feature allowlist (`features`):** Restricts tools via `?features=docs,database,development,branching` to cut prompt bloat and blast radius.
* **Read-only guard (`read_only=true`):** Enforces read-only access at both the `MCP` server and `Postgres` role boundary.
* **`database` tool group:** Lists tables, inspects schemas, runs `SQL`, and applies migrations with confirm gates.
* **`debugging` and `development`:** Exposes read-only logs, advisors, live `TS` type generation, and project URLs.
* **`branching` tool group:** Offers `list_branches`, `create_branch`, `merge_branch`, `reset_branch`, and `delete_branch`.
* **Opt-in `functions` and `storage`:** Keeps `Edge Functions` deploy and `storage` tools off by default for least privilege.
* **`account`, `docs`, `notebooks`:** Covers project lifecycle, live doc lookup, and scratchpads.
* **`6`-container local stack:** Local emulation runs `PostgreSQL`, `PostgREST`, `GoTrue`, `Realtime`, `Storage API`, and `Studio` in `Docker`.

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

## Release Notes and Feature Evolution

* **`read_only` + `features` scoping:** Hardened `MCP` defaults with dynamic `OAuth`, URL feature allowlists, and `Postgres` role enforcement.
* **`mcp-server-supabase-v0.22.0` (`3,065` stars, pushed `2026-12-18`):** Active `Apache-2.0` release covering `branching`, `advisors`, and `docs`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** defaulting to `read_only=true` and minimal `features`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `?read_only=true` / `--read-only` | URL / CLI | Enforces read-only `Postgres` role | Default ON in `srx-mcp` |
| `?features=...` | URL / CLI | Exposes minimal tool groups | Required allowlist |
| `?project_ref=<ref>` | URL / CLI | Pins single target project | Scoped in `AgentPolicyGate` |
| `--access-token <pat>` | Secret | CI/CD Management API token | Sealed in host egress proxy |
| `http://localhost:54321/mcp` | Local CLI | Container-backed dev `MCP` | External Docker only |

---

## Developer Workflow Analysis

1. **Pin minimal `features`:** Enable only `docs,database,development,branching` instead of full account/storage tools.
2. **Default `read_only=true`:** Keep `Postgres` read-only unless a user explicitly approves migration writes via `Cedar`.
3. **Seal `PAT` in host proxy:** Never expose Management API tokens in agent subprocess env vars.
4. **Test migrations on branches:** Use `create_branch` off production or local offline `Dolt` via `DbBranchProvider`.
5. **Skip Docker when unused:** Non-Supabase repos run zero `Node.js` or `6`-container stacks.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** `mcp-server-supabase-v0.22.0` holds `3,065` GitHub stars with commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes no `stdio` cold-start latency, container idle RSS, or per-group token counts (`Unmeasured`).
* **Local stack footprint:** Emulating Supabase locally requires `6` distinct Docker containers (`PostgreSQL`, `PostgREST`, `GoTrue`, `Realtime`, `Storage API`, `Studio`).

---

## Security Posture, CVEs, and User Pain Points

* **Production mutation hazard:** Prompt injection can drive destructive `SQL` on production DBs if `read_only=true` is omitted.
* **Heavy local Docker tax:** Full local emulation needs `Docker Desktop` or `OrbStack` running `6` containers.
* **Cloud-bound branching:** Branch RPCs depend on `Supabase Cloud` plans; offline local parity stays unverified.
* **`Node.js` external runtime:** `stdio` execution relies on `Node.js`/`npx` outside Sharbh's single Rust binary.
* **Unbounded tool surface:** Omitting `?features=...` exposes lifecycle, deploy, and mutation tools needlessly.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.22.0` as of `2026-12-20`; un-scoped prod write access remains the critical risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` server (`3,065` stars, `v0.22.0`); `read_only=true` role guard; `features` allowlist; dynamic `OAuth`; branching hooks. |
| **Weaknesses** | Heavy `6`-container local Docker stack; `Node.js`/`npx` runtime; cloud-bound branching; wide surface if unscoped. |
| **Opportunities** | Reuse `read_only=true` + `features` allowlisting inside `srx-mcp` and attach existing Supabase repos cleanly (`FF-DB-002`). |
| **Threats** | Prompt-injected `SQL` hitting production databases when `read_only=true` or `PAT` isolation is omitted. |

### Strategic Takeaways

* **SO:** Connect Supabase repos to pinned `@supabase/mcp-server-supabase` with `read_only=true` and minimal `features` (`FF-DB-002`).
* **WO:** Keep non-Supabase workspaces free of `Docker` and `Node.js` using embedded `SQLite`/`DuckDB` and optional `Dolt` (`ADR-0001`, `ADR-0002`).
* **ST:** Seal Management API `PAT`s inside the host egress proxy and gate writes with `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never enable `functions`, `storage`, or mutating DB tools by default (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Supabase MCP` (`Apache-2.0` `Interop`) | `Prisma` (`mcp.prisma.io`) | `Sharbh` Local DB (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`Supabase` cloud paid) | Proprietary remote `MCP` | `MIT` core (`$0`) | Open defaults |
| **Idle Footprint** | `Node.js` / `6`-container Docker | Cloud SaaS endpoint | Embedded `SQLite`/`DuckDB` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs local `6`-container stack | Blocked (cloud OAuth) | Full `AirgapLocal` default | Local-first |
| **Least Privilege** | `read_only=true` + `features` | Cloud OAuth scopes | `Cedar` + `READ ONLY` guard | Fail-closed |
| **Sharbh Status** | Optional `MCP` `Interop` | Excluded remote `MCP` | Built-in local path | Sealed `PAT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Supabase App Dev** | Inspect schemas & logs safely. | Prod `SQL` mutation fear. | Zero; add `?read_only=true`. | Minimal `features` default. |
| **Security Engineer** | Stop `PAT` leaks and write drift. | Static `PAT`s in `.mcp.json`. | Low; seal token in proxy. | Host proxy + `Cedar` gate. |
| **Solo Local Dev** | Avoid `6`-container Docker tax. | `OrbStack` drains laptop RAM. | Zero; use `SQLite`/`Dolt`. | Zero-container local core. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue `npx` package mimics server. | Pinned package version. | Pin digest / local install path. |
| **Tampering** | Prompt injection drops prod table. | `read_only=true` + `project_ref`. | Default read-only unconditionally. |
| **Repudiation** | Disputed migration or branch merge. | Confirm gates / cloud logs. | Log `project_ref` + digest in receipt. |
| **Information Disclosure** | `PAT` leaked in worker env. | Dynamic `OAuth` preferred. | Seal `PAT` inside host proxy only. |
| **Denial of Service** | Heavy `SQL` scan locks project DB. | Feature scoping. | Enforce timeouts & row limits. |
| **Elevation of Privilege** | Unscoped `features` exposes `storage`. | Opt-in allowlist flag. | Require explicit `features` param. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Missing `read_only=true` on prod** | Critical | Medium | Destructive prod `SQL` | `srx-mcp` config gate | Block prod `project_ref` writes. |
| **`PAT` leaked inside subprocess env** | Critical | Medium | Full org account takeover | Secret scanner | Rotate `PAT`; seal in host proxy. |
| **Unscoped `features` token bloat** | Low | High | Wasted context + wide tools | Schema size check | Pin minimal `features` list. |
| **`6`-container local RAM spike** | Medium | High | Laptop slowdown | `srx diag top` | Stop stack when outside Supabase. |
| **Cloud branching outage offline** | Medium | Low | Blocked remote migration test | HTTP error check | Use local `Dolt` branch offline. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack web developers, startup product teams, and AI app builders who run `PostgreSQL`, `PostgREST`, `GoTrue`, and `Supabase Cloud` projects. |
| **Positioning & Messaging** | Delivers official `MCP` database, docs, logs, and branching access (`v0.22.0`) guarded by dynamic `OAuth`, `?read_only=true`, and `?features=` allowlists. |
| **Distribution & Acquisition Channels** | `supabase/mcp` (`3,069` stars, `Apache-2.0`), `npx @supabase/mcp-server-supabase`, hosted `https://mcp.supabase.com/mcp`, and local `Supabase CLI` (`localhost:54321/mcp`). |
| **Pricing, Packaging & Monetization** | `MCP` server code is `$0` `Apache-2.0`; hosted remote `MCP` and cloud database branching tie into commercial *Supabase Cloud* plans (`Undisclosed` tier table in dossier). |
| **Sales Motion & Adoption Loop** | Zero-cost `npx` `stdio` or local `6`-container Docker stack setup inside `Cursor`, `Claude Code`, and `VS Code` pulls teams toward *Supabase Cloud* hosting and branching. |
| **Ecosystem, Partnerships & Moats** | Integrated `PostgreSQL` + `Auth` + `Storage` + `Studio` platform, `read_only=true` Postgres role guards, and native database branching RPCs. |
| **Retention, Expansion & Risks** | Production mutation fear without `read_only=true`, heavy `6`-container local Docker RAM tax, `Node.js` dependency, and cloud-bound branching limit offline workspaces. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect Supabase projects to pinned `@supabase/mcp-server-supabase` strictly as an optional out-of-process `Interop` (`FF-DB-002`, `ADR-0001`).
* **Zero-lock-in land-and-expand path:** Default `srx-mcp` to `?read_only=true` and minimal `?features=docs,database,development,branching`, and seal Management API `PAT`s inside the host egress proxy (`ADR-0004`, `ADR-0005`, `ADR-0007`). Serve non-Supabase or offline branch tasks locally via embedded `SQLite`/`DuckDB` and `Dolt` behind `DbBranchProvider` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Boundary messaging:** Keep `Docker Desktop`, `Node.js`, and `6`-container stacks off solo developer laptops unless an active Supabase project explicitly requests them.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` server demonstrating `read_only=true` `Postgres` role enforcement, `features` allowlisting, and dynamic `OAuth`.
* First-class database branching hooks reduce migration mistakes against shared schemas.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** For Supabase repos, connects to pinned `@supabase/mcp-server-supabase` (or user-global URL) behind `AgentPolicyGate`, `Cedar` policy, and the host egress proxy—defaulting to `read_only=true` and minimal `features` (`ADR-0001`, `ADR-0004`, `FF-DB-002`).
* **Zero Docker tax locally:** Non-Supabase workspaces run zero `Node.js` or `Docker` stacks, using embedded `SQLite`/`DuckDB` and optional offline `Dolt` branching behind `DbBranchProvider` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Sealed credentials:** `Supabase` Management API tokens inject solely inside the host egress proxy and never enter worker env vars (`ADR-0005`, `ADR-0006`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring `Docker Desktop`/`OrbStack` or cloud accounts for baseline local ADE workflows.
* Enabling mutating database, `Edge Functions`, or `storage` `MCP` tools by default when read-only scoping suffices.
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
