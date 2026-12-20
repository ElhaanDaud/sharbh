# Superset / Paradev (`ParadevAI/Paradev`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ParadevAI/Paradev](https://github.com/ParadevAI/Paradev) *(formerly `superset-sh/superset`; unrelated to Apache Superset BI)*
* **Access & License:** Open-source, **MIT** *(relicensed Nov 2026; optional cloud sync and team services are commercial)*
* **Language / Stack:** **TypeScript / Electron** desktop app + `paradev` / `superset` CLI + `@superset_sh/sdk` + built-in **MCP** server + dynamic port-routing browser preview
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ParadevAI/Paradev` | SPDX `MIT` | release `desktop-v2.0.21` | stars `17,566` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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
