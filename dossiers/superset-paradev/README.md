# Superset / Paradev (`ParadevAI/Paradev`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ParadevAI/Paradev](https://github.com/ParadevAI/Paradev) *(formerly `superset-sh/superset`; unrelated to Apache Superset BI)*
* **Access & License:** Open-source, **MIT** *(relicensed Nov 2026; optional cloud sync and team services are commercial)*
* **Language / Stack:** **TypeScript / Electron** desktop app + `paradev` / `superset` CLI + `@superset_sh/sdk` + built-in **MCP** server + dynamic port-routing browser preview
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ParadevAI/Paradev` | SPDX `MIT` | release `desktop-v2.0.21` | stars `17,598` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `paradev` CLI (retains legacy `superset` alias) to manage workspaces, terminals, and hosts. |
| **TUI** | None | Electron desktop GUI + automation CLI; no standalone SSH TUI. |
| **Desktop GUI** | Native (Electron) | Cross-platform Electron workspace running parallel CLI agents inside isolated worktrees. |
| **IDE** | Partial | Integrated file tree, Changes/Diff viewer, PR creation via `gh`, and preview browser; not a full LSP IDE. |
| **Web** | Companion | Dynamic local port-routing previews run per worktree; optional cloud sync is commercial. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Legacy CLI alias:** Retains `superset` command alias alongside `paradev` after the rebrand from `superset-sh/superset`.
* **Self-driving MCP + SDK:** Exposes a built-in MCP server and `@superset_sh/sdk` (TypeScript) so running coding agents spawn child workspaces and manage peer agents programmatically.
* **BYO-subscription model:** Runs user-installed `Claude Code`, `Codex`, `OpenCode`, and `Gemini CLI` directly instead of proxying LLM traffic.

---

## Core Concepts and Technical Mechanisms

* **Git worktree-per-workspace isolation:** Spawns every parallel task inside its own dedicated Git worktree, branch, and terminal pane while sharing the underlying Git object database efficiently.
* **Dynamic port routing for concurrent previews:** Assigns isolated preview routes for parallel local dev servers so multiple worktree instances run simultaneously without localhost port collisions inside the embedded browser pane.
* **Unified review surface:** Combines file tree, live terminal panes, chat panel, inline Changes/Diff reviewer, commits, and GitHub (`gh`) PR submission inside one Electron shell.
* **Programmatic multi-agent control (`MCP` + SDK):** Allows coordinator agents to spin up child workspaces and steer peer sessions via MCP tools and `@superset_sh/sdk`.
* **Permissive core + commercial cloud:** Relicensed core desktop/CLI to `MIT` (Nov 2026), keeping individual local orchestration free while charging for optional hosted team/sync services.
* **Declarative lifecycle config:** Reads `.superset/config.json` or `.paradev/config.json` with `setup`, `teardown`, and `run` arrays for automated worktree bootstrap and cleanup.
* **Local contributor isolation:** Uses `./.superset/setup.local.sh` to isolate app identity, local ports, and Postgres/Redis instances across concurrent dev worktrees.
* **Legacy compatibility alias:** Retains the `superset` CLI alias and `.superset/config.json` path after the rebrand from `superset-sh/superset` to `ParadevAI/Paradev`.
* **Companion mobile sync (`desktop-v2.0.21`):** Connects Pro/Team iOS, iPadOS, and Android apps for live monitoring, diff inspection, voice dictation, screenshot attachments, and PR merges.

```mermaid
flowchart LR
    Ui["Paradev Electron UI (Files / Diff / Browser)"] --> Orch["Workspace Orchestrator (MIT)"]
    Sdk["paradev CLI / MCP Server / @superset_sh/sdk"] --> Orch
    Orch --> W1["Worktree 1 (Claude Code + Port A)"]
    Orch --> W2["Worktree 2 (Codex + Port B)"]
    Orch --> W3["Worktree 3 (OpenCode + Port C)"]
    W1 --> Pr["Changes / Diff Viewer + gh PR"]
    W2 --> Pr
    W3 --> Pr
```

---

## Release Notes and Feature Evolution

* **2026 Rebrand (`superset-sh/superset` -> `ParadevAI/Paradev`):** Relicensed core desktop and CLI to `MIT` (Nov 2026) while preserving the `superset` CLI alias and `.superset/config.json` path for backwards compatibility.
* **`desktop-v2.0.21` (Dec 2026):** Followed the `v2.0` architectural rewrite with real-time **Paradev Cloud** workspaces, expanded automation trigger details, multi-agent session improvements, and iOS/Android companion apps included on Pro/Team plans.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace config (`.superset/config.json` / `.paradev/config.json`):** Declares lifecycle command arrays:
  * `setup`: runs on new worktree creation (for example `./.superset/setup.sh`).
  * `teardown`: runs when archiving or deleting a worktree (for example `./.superset/teardown.sh`).
  * `run`: launches dev servers automatically surfaced inside Paradev's port manager and embedded preview browser.
* **Local contributor script:** `./.superset/setup.local.sh` isolates app identity, ports, and Postgres/Redis instances across parallel dev worktrees.
* **Mobile sync:** Links iOS/iPadOS and Android companion apps (Pro/Team tiers) for live monitoring, diff inspection, voice dictation, screenshot attachments, and PR merging.

---

## Developer Workflow Analysis

1. **Automated workspace bootstrap:** Developer creates a workspace; Paradev spawns a linked Git worktree and runs `.superset/config.json` `setup` scripts.
2. **Collision-free parallel previews:** Paradev runs `run` commands with dynamic port routing so multiple frontend/API worktrees open live previews simultaneously.
3. **Agent-spawns-agent:** Coordinator agents invoke the built-in `MCP` server or `@superset_sh/sdk` to spin up child workspaces programmatically.
4. **Diff review & PR landing:** Developer checks diffs inline, submits PRs via `gh`, and triggers `teardown` hooks when archiving.
5. **Mobile follow-up:** On Pro/Team tiers, developer inspects syntax-highlighted diffs, attaches screenshots, and merges PRs from iOS or Android.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `17,566` GitHub stars (`ParadevAI/Paradev`, `desktop-v2.0.21`, pushed `2026-12-20`).
* **Electron RSS and port-router latency:** Exact idle RSS and multi-worktree spawn timings vs. Sharbh `srxd` + `srx-vcs` remain `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Launches external agent CLIs and dev servers directly in local Git worktrees with host user privileges. Omits `Cedar` capability policies, credential-injecting egress proxies, or microVM isolation.
* **CVEs and advisories:** No major standalone NVD CVE disclosed for `ParadevAI/Paradev` as of `2026-12-20`.
* **Electron + Chromium bloat (pain point):** Running Electron plus embedded preview browsers across parallel workspaces inflates idle RAM well beyond pure-Rust kernels.
* **No local sequential merge queue (pain point):** Integrates through GitHub PRs (`gh`) rather than a local verify-before-merge `Refinery` queue or blind `srx-oracle` gate.
* **CLI/brand rename churn (pain point):** Rebranding from `superset-sh/superset` to `ParadevAI/Paradev` creates alias and doc lookup friction.

---

## Architectural Trade-offs and Limitations

* **Electron runtime footprint:** High baseline RAM and Node/npm supply-chain maintenance relative to pure-Rust `srxd` + `srx-ui`.
* **Plain Git worktrees without CoW cloning:** Slower checkout and larger disk usage on monorepos than `APFS clonefile` / `FICLONE` CoW snapshots.
* **No native code editor, LSP, or sandbox:** Relies on external CLIs and `gh` PR reviews with zero OS confinement or `Cedar` rules.
* **Commercial cloud boundary:** Team sync and remote infrastructure remain proprietary add-ons.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` relicense (Nov 2026) with `17,566` stars and active `desktop-v2.0.21` cadence (`2026-12-20`). | Electron desktop shell plus embedded Chromium previews inflate idle RAM relative to pure-Rust runtimes. |
| Dynamic per-worktree dev-server port routing removes localhost collisions during parallel web-app runs. | Plain Git worktrees copy full working trees on monorepos instead of `APFS clonefile` / `FICLONE` CoW snapshots. |
| Built-in `MCP` server and `@superset_sh/sdk` let coordinator agents spawn and steer child workspaces cleanly. | Launches external CLIs and `setup`/`run` hooks unsandboxed with zero `Cedar` policy or credential proxy layer. |
| Unified diff review, `gh` PR flow, and Pro/Team mobile companion apps cover desktop-to-phone workflows. | Rebrand from `superset-sh/superset` to `ParadevAI/Paradev` adds alias and doc lookup churn. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate dynamic port routing inside Sharbh's `ResourceLeaseBroker` for zero-collision parallel previews. | Commercial-only **Paradev Cloud** and mobile sync create feature-tier lock-in for teams wanting zero SaaS. |
| Attract Conductor refugees seeking an open `MIT` desktop worktree orchestrator before early 2027. | Electron/Chromium security maintenance and Node/npm supply-chain churn consume engineering bandwidth. |
| Keep `.paradev/config.json` / `.superset/config.json` hook semantics easy to import into `srx` projects. | Native pure-Rust orchestrators (`orca`, Sharbh) target dramatically lower memory and faster CoW spawns. |
| Pair agent-spawns-agent `MCP` APIs with deterministic Task DAGs and `Refinery` merge queues. | Unsandboxed parallel dev servers and agent CLIs increase risk of local credential or port hijacking. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt Paradev's dynamic port-routing ergonomics and agent-spawns-agent `MCP` primitives inside `MIT` pure-Rust `srxd` + `ResourceLeaseBroker`.
* **WO (Weaknesses + Opportunities):** Replace Electron/Chromium per-window bloat and plain `git worktree` checkouts with `gpui`, lazy `srx-webview`, and CoW snapshots.
* **ST (Strengths + Threats):** Deliver free zero-SaaS `iroh` P2P mobile/tablet/TV sync to counter commercial-only team cloud tiers.
* **WT (Weaknesses + Threats):** Never execute untrusted `setup`/`run` scripts with ambient host secrets; enforce `Tier2OsSandbox` + `Cedar` capability policies.

## Competitive Positioning and TCO

| Dimension | Superset / Paradev (`desktop-v2.0.21`) | Direct Rivals (`conductor` / `vibe-kanban`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` local core; **Paradev Cloud** and iOS/Android mobile sync sit on commercial Pro/Team plans (`Undisclosed` exact tier rates in repo). | `conductor`: proprietary, sunsetting early 2027. `vibe-kanban`: `Apache-2.0` community OSS. | `MIT` pure-Rust core across all six surfaces including zero-SaaS `iroh` P2P mobile sync. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness; Electron + embedded Chromium preview browsers elevate idle RAM. | `conductor`: closed macOS app (`Unmeasured`). `vibe-kanban`: Rust `Axum` + browser tab. | `<50 MB` idle `srxd` daemon + native `gpui` / `Ratatui`; previews isolated in lazy `srx-webview`. |
| **Offline / Air-Gap** | Local worktree management works offline; wrapped CLIs and Paradev Cloud require internet. | `conductor`: cloud retired. `vibe-kanban`: local board offline. | Full air-gapped runtime via `srx-llm` local models and direct LAN/P2P `iroh` sync. |
| **Extensibility** | `paradev`/`superset` CLI, `MCP` server, `@superset_sh/sdk`, and `.superset/config.json` hooks. | `conductor`: `conductor.json` only. `vibe-kanban`: `MCP` + repo scripts. | `MCP`, `ACP` v2, Task DAG IR, `.agents/` rules, and `WASI 0.3` plugins. |
| **Governance / License** | `MIT` core (relicensed Nov 2026); proprietary cloud/team sync add-ons. | `conductor`: Meta proprietary (EOL 2027). `vibe-kanban`: `Apache-2.0`. | `MIT` core with strict permissive crate allowlist and no proprietary cloud gate. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Web-App Engineer** | Run 3–5 frontend/API worktrees with isolated live browser previews and zero port collisions. | Electron plus multiple Chromium panes consume heavy RAM and plain Git worktrees bloat disk. | Low: `.superset/config.json` (`setup`/`teardown`/`run`) translates cleanly to task hooks. | `ResourceLeaseBroker` port leases + lazy `srx-webview` + instant `APFS clonefile`/`FICLONE` worktrees. |
| **Agent-Framework Builder** | Let coordinator agents spawn child workspaces and inspect peer diffs programmatically. | No local `Refinery` merge queue, blind `srx-oracle` gate, or `Cedar` limits on spawned child agents. | Low: standard `MCP` tool patterns and Git branches migrate cleanly. | First-class Task DAG IR + single-active-lease `srx-kernel` + sandboxed child worker budgets. |
| **Distributed Team Lead** | Review diffs, attach screenshots, and approve PRs from mobile while local devboxes run agents. | Mobile companion apps and real-time sync require paid Pro/Team **Paradev Cloud**. | Medium: team workflows tied to hosted cloud accounts and rebrand migration. | Zero-SaaS `iroh` P2P mobile, tablet, and TV surfaces included under `MIT`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Superset / Paradev | Current Mitigation (`desktop-v2.0.21`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rebrand alias confusion (`superset` vs `paradev`) or spoofed remote companion connection. | Retains `superset` CLI alias; Pro/Team cloud handles companion auth. | Mutual Ed25519 device pairing over `iroh` QUIC and canonical `srx` binary namespace. |
| **Tampering** | Untrusted repository `.superset/config.json` (`setup`/`run`) executes hostile commands on spawn. | Relies on user review; no fail-closed repo trust gate or `Cedar` policy engine. | Fail-closed workspace trust gate before any hook runs; isolate inside ephemeral CoW worktree. |
| **Repudiation** | Child workspaces spawned via `@superset_sh/sdk` or `MCP` make edits with fragmented logs. | Git commits and `gh` PR history track landed changes only. | Hash-chained `srx-audit` WAL records parent-child lease trees, tool spans, and oracle receipts. |
| **Information Disclosure** | Parallel dev servers and external agent CLIs read shared `.env` files and host credentials. | `./.superset/setup.local.sh` isolates ports/DBs by convention only. | Zero ambient secrets inside sandboxes; host `ByoProxyInjected` egress scopes credentials per worktree. |
| **Denial of Service** | Unbounded Electron previews or child-agent spawns exhaust RAM, CPU, and local ports. | Dynamic port routing reduces port clashes; no hard spawn/budget circuit breakers. | `ResourceLeaseBroker` caps concurrent workers, VRAM, RAM, and ports plus 5 `srx-flow` breakers. |
| **Elevation of Privilege** | Coordinator agent spawns unsandboxed child CLI with full host user privileges via `MCP`. | No OS sandbox wrapper or `Cedar` capability ceiling on child workspaces. | Enforce `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` with monotonic capability attenuation. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Electron + Chromium panes saturate laptop RAM** | Medium | High | OS swapping slows builds, tests, and editor typing across worktrees. | High memory pressure in Activity Monitor / `ps`. | Native `gpui` desktop + lazy `srx-webview` keep idle daemon under `50 MB`. |
| **Malicious `setup` hook runs with host user access** | Critical | Medium | Host SSH keys, `.env` secrets, and user files compromised. | Unexpected file writes outside worktree or outbound traffic. | Quarantine untrusted repos; run all setup hooks inside `srx-sandbox`. |
| **Recursive `MCP`/SDK child-agent spawn fork bomb** | High | Medium | Runaway API bills and frozen workstation from nested workspaces. | Sudden spike in active worktrees and CLI child processes. | Enforce monotonic DAG depth limits and hard budget circuit breakers in `srx-flow`. |
| **Plain Git worktrees exhaust SSD on monorepos** | Medium | High | Slow checkouts and gigabytes of duplicated build/dependency trees. | Low disk warning during workspace creation. | Switch to `APFS clonefile` / `FICLONE` CoW snapshots (`srx-vcs`). |
| **`superset` -> `paradev` rename breaks CI/docs** | Low | Medium | Failed CLI scripts or misconfigured `.superset/config.json` paths. | Command-not-found errors or missing config warnings. | Support canonical `srx` naming from day one with versioned config migrations. |
| **Parallel `gh` PR merges conflict on `main`** | High | Medium | Broken builds after concurrent unverified PR merges. | Failed post-merge CI on target branch. | Route all finished branches through sequential `Refinery` + blind `srx-oracle`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Parallel web-app engineers, agent-framework builders, and distributed team leads run multiple CLI agents across local worktrees. Individual developers adopt the `MIT` desktop app; teams buy commercial Pro/Team cloud sync. |
| **Positioning & Messaging** | Paradev (formerly Superset) positions as an `MIT` desktop worktree orchestrator with dynamic port-routing previews and built-in `MCP` control. Messaging pairs free local BYO-subscription orchestration with real-time **Paradev Cloud** and mobile companion apps. |
| **Distribution & Acquisition Channels** | Distribution runs through GitHub (`ParadevAI/Paradev`, `17,598` stars, `desktop-v2.0.21`), the `paradev`/`superset` CLI, and `@superset_sh/sdk`. Relicensing to `MIT` in November 2026 also targets developers leaving proprietary tools like Conductor. |
| **Pricing, Packaging & Monetization** | Core desktop and CLI are free under `MIT` (users bring `Claude Code`, `Codex`, `OpenCode`, or `Gemini CLI` subscriptions). **Paradev Cloud** and iOS/iPadOS/Android companion apps sit on commercial Pro/Team tiers (`Undisclosed` exact rates in repo). |
| **Sales Motion & Adoption Loop** | Product-led growth starts with the Electron desktop app and `.superset/config.json` or `.paradev/config.json` hooks (`setup`, `teardown`, `run`). Expansion converts local users into Pro/Team cloud subscribers for mobile diff review and PR merges. |
| **Ecosystem, Partnerships & Moats** | Moats combine dynamic per-worktree port routing, agent-spawns-agent `MCP` APIs, `@superset_sh/sdk`, and `gh` PR integration. Legacy `superset` aliases and `.superset/setup.local.sh` preserve continuity after the rebrand from `superset-sh/superset`. |
| **Retention, Expansion & Risks** | Mobile companion sync and cloud workspaces drive team retention. Risks include Electron/Chromium RAM bloat, plain Git worktree disk growth on monorepos, unsandboxed `setup`/`run` hooks, and rebrand lookup churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target teams hit by Electron RAM bloat or slow plain Git worktree checkouts. Also reach teams avoiding paid **Paradev Cloud** for mobile sync.
* **Migration and proof-of-value:** Convert `.paradev/config.json` hooks into `srxd` Task DAGs with `ResourceLeaseBroker` port leases and `srx-vcs` CoW snapshots. Pair `srx-webview`, `srx-ui` (`gpui`), `Refinery`, and `srx-oracle` (`ADR-0001`, `ADR-0002`, `FF-001` to `FF-008`).
* **Counter-messaging:** Ship zero-SaaS `iroh` P2P sync across Web, Mobile, Tablet, and TV under `MIT`. Add `Cedar` sandboxes and `<50 MB` idle `srxd` with no Electron tax.

---

## How Sharbh Surpasses or Uses This

### What Makes Superset / Paradev Effective Today

* Dynamic per-worktree dev-server port routing removes one of the most annoying friction points of parallel web-app agent runs.
* Permissive `MIT` relicensing plus clean MCP/`SDK` control planes let agents drive peer workspaces reliably.

### How Sharbh Outperforms or Uses It

* **Zero-Electron pure-Rust orchestrator (`srxd` + `srx-vcs` + `srx-ui`):** Replaces Electron with native `gpui` + `Ratatui` (`<50 MB` idle `srxd`), keeping embedded previews isolated inside lazy `v0.2.0` `srx-webview` (`ADR-0001`, `ADR-0002`, `FF-001`..`FF-008`).
* **Instant CoW worktrees & scoped port leasing:** Uses `APFS clonefile` / `FICLONE` snapshots tied to `jj` `ChangeId` stacks plus `ResourceLeaseBroker` port/VRAM/CPU leases.
* **Local `Refinery` + `Cedar` sandbox:** Adds sequential verify-before-merge queues, blind `srx-oracle` holdouts, and OS confinement with zero commercial sync lock-in. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron desktop shell with embedded Chromium overhead per window.
* Unsandboxed parallel agent CLIs and setup scripts sharing host credentials.
* Commercial-only team sync lacking zero-SaaS `iroh` P2P collaboration.

---

## Primary Sources

* [Paradev GitHub Repository](https://github.com/ParadevAI/Paradev)
* [Paradev Releases (`desktop-v2.0.21`)](https://github.com/ParadevAI/Paradev/releases)
* [OpenOrchestrators — Superset to Paradev Summary](https://openorchestrators.org)
* [Paradev `@superset_sh/sdk` Overview](https://github.com/ParadevAI/Paradev)

---

## Cross-References

* [Conductor Dossier](../conductor/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Orca Dossier](../orca/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
