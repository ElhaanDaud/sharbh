# 5ire

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [nanbingxyz/5ire](https://github.com/nanbingxyz/5ire) | [5ire.app](https://5ire.app)
* **Access & License:** Source-available, **Modified Apache-2.0 with Commercial Addendum** *(GitHub API reports `NOASSERTION`; Section 3.2 mandates a paid commercial license for modified distribution serving more than `10` enterprise users, hardware/product sales, or sensitive government/education procurement — excluded from Sharbh reuse)*
* **Language / Stack:** **TypeScript / Electron** cross-platform desktop AI assistant and MCP client (`Drizzle` ORM local DB, Biome)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **5ire** (`nanbingxyz/5ire`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nanbingxyz/5ire` | SPDX `NOASSERTION` | release `v0.15.4` | stars `5,384` | pushed `2026-12-10` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop GUI application rather than a scriptable CLI agent. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full | Cross-platform Electron desktop assistant and MCP client. |
| **IDE** | None | Not a code editor, diff viewer, or IDE plugin. |
| **Web** | None | Local desktop client; `5ire.app` hosts product documentation and downloads. |
| **Mobile** | None | No native mobile app documented in the root README. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Prerequisite toolchains:** Enabling MCP tool features requires external runtimes documented in `INSTALLATION.md` (for example, `node`/`npx` or `python`/`uvx`).
* **Database migrations:** Ships `drizzle.config.ts` and `drizzle/` schema migrations for local SQLite conversation, bookmark, and prompt storage.
* **Commercial split:** Separates "Community Edition" (restricted `Apache-2.0` addendum) from a proprietary "Commercial Edition" license.

---

## Core Concepts and Technical Mechanisms

* **Electron multi-process split:** Separates OS integration inside `src/main/` (`Node.js`) from the React desktop interface inside `src/renderer/`.
* **Preload IPC boundary:** Connects renderer panels to host capabilities through preload scripts and Electron `contextBridge` APIs.
* **MCP client transport support:** Manages external `MCP` server lifecycles over `stdio`, `SSE`, and streamable `HTTP` transports.
* **MCP server registry schema:** Configures connected tools with `mcpServers` JSON entries and spawns host runtimes such as `node`, `npx`, `python`, or `uvx`.
* **Local Drizzle persistence:** Stores chats, prompts, and bookmarks in local `SQLite` tables managed by `drizzle-orm`, `drizzle.config.ts`, and `drizzle/` migrations.
* **Migration generation script:** Produces versioned SQL schema migrations through `drizzle-kit` (`generate:drizzle`) without a remote database server.
* **Local knowledge base:** Indexes user documents locally for retrieval-augmented generation inside desktop chats without mandatory cloud uploads.
* **Productivity and analytics panels:** Combines a reusable prompts library, bookmarks, keyword quick search, and a local usage analytics dashboard.
* **Cross-platform build pipeline:** Packages installers for Windows, macOS, and Linux from one `TypeScript` codebase via `.erb/` and `build/` templates.
* **Repository lint and commit gates:** Enforces formatting and commit rules through `biome.json`, `.editorconfig`, `.husky/`, and `.better-commits.json`.
* **Non-OSI commercial boundary:** Restricts modified distribution above 10 enterprise users under Section 3.2 of `LICENSE` (`Apache-2.0` addendum).

```mermaid
flowchart LR
    Ui["5ire Desktop (Electron / TS)"] --> Db["Local DB (Drizzle + Migrations)"]
    Ui --> Kb["Local Knowledge Base + Quick Search"]
    Ui --> Lib["Prompts Library + Bookmarks + Analytics"]
    Ui --> Mcp["MCP Server Discovery & Tool Runner"]
```

---

## Release Notes and Feature Evolution

* **`v0.15.4` (`2026-03-18`, pushed `2026-12-10`, `5,384` stars, `478` forks, `NOASSERTION` / Modified `Apache-2.0`):** Active desktop MCP client with `Drizzle`-backed local storage, local knowledge base, prompts library, bookmarks, usage analytics, and MCP server discovery.

---

## Application Settings, Keybindings, and Configuration Schema

* **Database layer:** Manages local persistence via `drizzle.config.ts` and generated SQL files under `drizzle/`.
* **Lint and format tooling:** Configures `biome.json`, `.editorconfig`, `.husky/`, and `.better-commits.json`.
* **External MCP prerequisites:** Relies on operator-installed host runtimes (`INSTALLATION.md`) to spawn MCP tool servers.
* **Attribution clause:** Modified copies must drop the `5ire` brand and display `"This product is based on 5ire Community Edition and is not affiliated with 5ire."`

---

## Developer Workflow Analysis

1. **Install desktop app:** User downloads a prebuilt Electron package from `5ire.app` or builds from source.
2. **Install MCP prerequisites:** User configures local runtimes required by desired MCP servers.
3. **Attach providers and tools:** User configures LLM provider API keys and enables discovered MCP servers.
4. **Query and organize:** User searches conversations, saves bookmarks, reuses prompts, and inspects usage analytics.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Electron desktop shell incurs Chromium + Node.js baseline memory).
* **GitHub traction:** `5,384` stars and `478` forks on `nanbingxyz/5ire` (`v0.15.4`).

---

## Security Posture, CVEs, and User Pain Points

* **License disqualification (Section 3.2):** Root `LICENSE` modifies `Apache-2.0` with non-OSI commercial restrictions (`>10` enterprise users, commercial hardware/product embedding, sensitive government/education procurement) plus mandatory attribution disclaimers. Sharbh strictly excludes this repo.
* **Electron and external runtime surface:** Spawning host MCP servers from an Electron app without uniform OS sandboxing exposes workstations to un-confined subprocess execution.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `119` open issues; requires manual external MCP runtime setup; source-available terms block permissive enterprise forks.

---

## Architectural Trade-offs and Limitations

* **Non-OSI license rider:** Modified `Apache-2.0` fails Sharbh's Cargo/code license allowlist (`AGENTS.md`).
* **Chat assistant vs full ADE:** Lacks code editing, Git diffs, CoW worktrees, `Refinery` merge queues, CLI/TUI parity, and mobile control.
* **Electron memory tax:** Heavy Chromium footprint compared to a pure-Rust daemon and GPU-accelerated GUI (`srx-gui`).

---

## SWOT Analysis

* **Strengths:** Polished cross-platform MCP client UX, local knowledge base, prompts library, bookmarks, usage analytics, quick search, and `5,384` stars.
* **Weaknesses:** **Modified `Apache-2.0` source-available rider (`Disqualified`)**, Electron RAM overhead, no CLI/TUI or Git/worktree workflow, and manual MCP runtime setup.
* **Opportunities:** Validates demand for built-in usage analytics, searchable local history, and low-friction MCP discovery inside Sharbh's `MIT` desktop UI.
* **Threats:** Non-OSI license clauses disguised behind `Apache-2.0` wording and GitHub's `NOASSERTION` badge trap unwary forks.

---

## Competitive Positioning and TCO

| Dimension | 5ire (`v0.15.4`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **Modified Apache-2.0 (`Disqualified`)** | Clean-room `MIT` core |
| Runtime shell | Electron (TypeScript) | Pure-Rust `srx-gui` + `srxd` |
| CLI / TUI parity | None (GUI only) | Full 6-surface parity (`ADR-0001`) |
| Code / Git ADE | None | Editor, CoW worktrees, `Refinery` |
| Search & analytics | Local DB search + usage panel | SQLite FTS5 + `srx-audit.db` cost ledger |
| Code reuse status | Excluded strictly | Zero code, prompt, or schema reuse |

* **Operational TCO:** Clean `MIT` licensing and pure-Rust binaries avoid enterprise license negotiations and Electron memory bloat.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Desktop MCP explorer:** Wants a visual interface to attach MCP tools, manage prompts, and search past chats.
* **Cost-tracking operator:** Wants local usage analytics without hosted observability SaaS.
* **Enterprise buyer:** Needs unambiguous `MIT`/`Apache-2.0` terms without a `10`-user commercial trigger.
* **Switching costs:** Low for Sharbh; MCP servers and SQLite search concepts translate directly with zero legal riders.

---

## STRIDE Threat Model

| Category | Risk in 5ire (`v0.15.4`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | GitHub `NOASSERTION` hides license addendum | Mandatory root `LICENSE` verification gate |
| **Tampering** | Accidental modified `Apache-2.0` code reuse | Strict `Disqualified` clean-room boundary |
| **Repudiation** | Local DB analytics lack cryptographic signing | Immutable `srx-audit.db` receipts |
| **Information Disclosure** | Host MCP subprocesses read Electron env/disk | `ByoProxyInjected` + `srx-sandbox` |
| **Denial of Service** | Electron multi-process RAM bloat | Lean pure-Rust `srxd` + bounded caches |
| **Elevation of Privilege** | Un-sandboxed `npx`/`uvx` tool execution | Fail-closed `Cedar` + `Landlock`/`Seatbelt` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Team ships modified fork to `>10` users | Commercial license breach | High | Legal/SPDX audit gate | Exclude strictly under `Disqualified` |
| Missing `node`/`uvx` breaks MCP tools | Silent tool failures | Medium | Dependency preflight check | Prefer signed `WASI 0.3` / bundled checks |
| Un-sandboxed MCP server runs host shell | Data or credential loss | High | `Cedar` policy block | Enforce default-deny OS sandbox |
| Large chat DB slows quick search | UI stalls | Low | Query latency telemetry | Use SQLite FTS5 incremental indexing |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Non-terminal desktop AI users and small teams under `10` seats who need GUI MCP discovery and local RAG chat. |
| **Positioning & Messaging** | Friendly TypeScript/Electron cross-platform MCP client that pairs local knowledge bases, prompt libraries, bookmarks, and built-in usage analytics. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`nanbingxyz/5ire`, `5,384` stars, `478` forks) plus prebuilt desktop downloads on `5ire.app` for Windows, macOS, and Linux. |
| **Pricing, Packaging & Monetization** | Dual split: free `Community Edition` under Modified `Apache-2.0` (`NOASSERTION`) and paid `Commercial Edition` (`Undisclosed` pricing) triggered above `10` enterprise users. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download (`v0.15.4`), manual host `node`/`uvx` setup (`INSTALLATION.md`), local SQLite (`Drizzle`) chat growth, and commercial license conversion at scale. |
| **Ecosystem, Partnerships & Moats** | Relies on external MCP server ecosystems; mandatory brand-removal and attribution clauses restrict white-label forks while offering zero code-editing moat. |
| **Retention, Expansion & Risks** | Local `Drizzle` chat history and bookmarks drive retention; Electron RAM overhead, un-sandboxed MCP subprocesses, `119` open issues, and Section 3.2 legal friction cap expansion. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target engineering teams blocked by `5ire`'s Section 3.2 `>10`-user commercial rider, mandatory attribution clause, and un-sandboxed Electron `npx`/`uvx` execution.
* **Migration to `MIT` pure-Rust crates:** Replace `Drizzle` chat storage, local RAG search, and MCP discovery with `MIT` `srx-gui`, `srxd`, SQLite FTS5, `srx-audit.db`, and `Cedar`/`srx-sandbox` (`ADR-0001`, `ADR-0005`, `ADR-0007`).
* **Auditability & governance messaging:** Market Sharbh as an unambiguous `MIT` ADE with zero `NOASSERTION` license riders, zero Chromium bloat, and six-surface parity (`Refinery` + CoW worktrees).

---

## How Sharbh Surpasses or Uses This

### What Makes 5ire Effective Today

* Packages MCP server discovery, local knowledge base, prompts library, bookmarks, quick search, and usage analytics into one approachable cross-platform desktop UI.
* Lowers entry barriers for non-terminal MCP users (`5,384` stars).

### How Sharbh Outperforms or Uses It

* **Pure `MIT` clean-room alternative:** Rebuilds local FTS5 search, prompt libraries, MCP discovery, and usage analytics in pure Rust with zero commercial user caps or attribution disclaimers (`AGENTS.md`).
* **Six-surface ADE parity:** Pairs GUI polish with CLI, TUI, Web, Mobile, code editing, CoW worktrees, and `Refinery` merge queues (`ADR-0001`, `ADR-0005`).
* **Zero-Electron footprint and OS sandboxing:** Eliminates Chromium baseline RAM and wraps every MCP server inside `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* **Modified `Apache-2.0` commercial addendum** imposing `>10`-user enterprise triggers and mandatory disclaimers.
* Desktop-only Electron architecture with zero CLI, TUI, or Git worktree support.
* Un-sandboxed host execution of external MCP runtimes.

---

## Primary Sources

* [nanbingxyz/5ire Repository (Modified Apache-2.0)](https://github.com/nanbingxyz/5ire)
* [5ire Official Site](https://5ire.app)
* [nanbingxyz/5ire Releases](https://github.com/nanbingxyz/5ire/releases)

---

## Cross-References

* [MCP Dossier](../mcp/README.md)
* [Jan Dossier](../jan/README.md)
* [Copyleft ADEs Cluster](../copyleft-ades/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
