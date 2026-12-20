# Copyleft, Source-Available, and Archived ADEs

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 32 quarantined repositories under copyleft, source-available, Commons Clause, deprecated, or archived status
* **Access & License:** Disqualified licenses (`AGPL-3.0`, `GPL-3.0`, `LGPL-3.0`, `MPL-2.0`, `FSL-1.1`, `BUSL-1.1`, `BSL-1.1`, Commons Clause) and archived repos
* **Language / Stack:** Rust, Go, TypeScript, C#, Dart, Swift, Python, and Electron/GPUI desktop or web apps
* **Sharbh Verdict:** **Disqualified**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Several quarantined tools wrap real agent CLIs inside terminals or headless runners. |
| **TUI** | Minimal | Most entries prefer desktop GUIs, Kanban boards, or web workspaces. |
| **Desktop GUI** | Strong | Electron, GPUI, Swift, and Tauri desktop apps form the bulk of this list. |
| **IDE** | Minimal | `matou` and `pi-desktop` add workbench panes without full LSP/DAP editors. |
| **Web** | Partial | `tlbx`, `ralphy`, `kandev`, and `owlspace` deliver self-hosted browser views. |
| **Mobile** | Partial | `tarobird`, `dsh-go`, `ade`, and `sesori` target iOS or Android companions. |
| **Tablet** | Minimal | Cross-device web or Flutter views work on tablets without dedicated layouts. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

---

## Core Concepts and Technical Mechanisms

This cluster quarantines 32 ADE and orchestrator repositories blocked by Sharbh's clean-room `MIT` license policy or inactive upstream status. Sharbh copies zero source code, prompts, schemas, or assets from any entry below.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **kandev** | `kdlbs/kandev` | `AGPL-3.0` | Go | Kanban board assigns a different agent per step behind human gates. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `topic-ade.json` |
| **tarobird** | `cloveric/tarobird` | `AGPL-3.0` | TypeScript | Chat-style self-hosted ADE lets phones resume desktop agent tasks. | `topic-ade.json` |
| **engrams** | `cortexapps/engrams` | `AGPL-3.0` | Rust | Enterprise software factory concept built in Rust under copyleft terms. | `topic-ade.json` |
| **Termic** | `simion/termic` | `AGPL-3.0` | Desktop | Wraps real CLI agents directly in terminal panes with no SDK layer. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **Tivano** | `elijah7x/tivano` | `AGPL-3.0` | Swift / macOS | Lead agent splits work across worktrees; second model reviews combined diff. | `awesome-agent-orchestrators.md` |
| **Maestro** | `RunMaestro/Maestro` | `AGPL-3.0` | Desktop | Runs spec-driven auto loops with a fresh agent session per task. | `awesome-agent-orchestrators.md` |
| **Agent Teams** | `777genius/agent-teams-ai` | `AGPL-3.0` | TypeScript | Desktop team coordinator routes work across many models and CLI agents. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md`, `topic-coding-agent.json` |
| **tlbx** | `tlbx-ai/tlbx` | `AGPL-3.0` | C# | Self-hosted browser app keeps real PTY sessions alive across devices. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **ADE** | `arul28/ade` | `AGPL-3.0` | Desktop / Mobile | Syncs parallel worktree agents across desktop, web, and iPhone clients. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **dsh-go** | `ccch1mneyyy/dsh-go` | `AGPL-3.0` | Dart | Runs DeepSeek Harness locally on phones or controls a host computer remotely. | `topic-coding-agent.json` |
| **trellis** | `mindfold-ai/trellis` | `AGPL-3.0` | TypeScript | Agent execution harness quarantined due to network copyleft license. | `topic-agentic-coding.json` |
| **locally-uncensored** | `purpledoubled/locally-uncensored` | `AGPL-3.0` | TypeScript | All-in-one local desktop studio bundles chat, media tools, and coding agent. | `awesome-cli-agents.md`, `topic-coding-agent.json` |
| **owlspace** | `owlfoundry/owlspace` | `AGPL-3.0` | Rust | Self-hosted Rust Kanban ADE links four agent CLIs through remote MCP. | `topic-ade.json` |
| **matou** | `icesword0760/matou` | `GPL-3.0` | Rust / GPUI | Native desktop workbench adds KV-cache tuning, fork DAGs, and worktrees. | `topic-git-worktree-agent.json` |
| **escouade** | `guillaume-gagnaire/escouade` | `GPL-3.0` | Rust | Cross-platform ADE covers plan, code, review, test, and parallel delivery. | `topic-git-worktree-agent.json` |
| **cleannest** | `n9896027/cleannest` | `GPL-3.0` | Swift / macOS | Cleans orphan MCP processes, stale worktrees, and port conflicts safely. | `topic-ade.json` |
| **Novadeck** | `novadeck-org/novadeck` | `GPL-3.0-or-later` | Desktop | Switches agent terminals across Focus, Grid, and Canvas views with one inbox. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Agentbox** | `savannahfeder/agentbox` | `GPL-3.0` | TypeScript | Runs per-task worktrees and notifies only on task finish or blocked state. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **monoloth** | `noahain/monoloth` | `GPL-3.0` | TypeScript | Agentic development environment wrapper for CLI coding agents. | `topic-ade.json` |
| **ralphy** | `paulocorcino/ralphy` | `GPL-3.0` | Rust | Self-hosted browser ADE runs coding agents overnight against GitHub issues. | `topic-ade.json` |
| **PI-Desktop** | `vastsa/pi-desktop` | `LGPL-3.0` | TypeScript / Rust | Electron shell pairs a Rust host core with `pi` plugins. | `awesome-cli-agents.md`, `topic-coding-agent.json` |
| **codex-host** | `bytepioneer-ai/codex-host` | `LGPL-3.0` | TypeScript | Multi-agent GUI offers cross-harness delegation, group chat, and remote sync. | `topic-coding-agent.json` |
| **sprawling-agents** | `2youg1/sprawling-agents` | `MPL-2.0` | Rust | Stores plain prompt files and hash-chained offline-verifiable context logs. | `topic-git-worktree-agent.json` |
| **Sesori** | `sesori-ai/sesori_apps_monorepo` | `FSL-1.1-ALv2` | Desktop / Mobile | Relays encrypted approvals and voice replies between desktop and phone apps. | `awesome-agent-orchestrators.md` |
| **loki-mode** | `asklokesh/loki-mode` | `BUSL-1.1` | Orchestrator | Runs multi-swarm SDLC flows with nine gates and blind three-reviewer audits. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **OtoDock** | `OtoDock/oto-dock` | `FSL-1.1` | Self-hosted | Models autonomous agent departments, dashboards, artifacts, and meeting views. | `awesome-agent-orchestrators.md` |
| **Switch** | `sandbox-quantum/switch` | `Apache-2.0 + Commons Clause` | Desktop / Server | Adds coding agents into Slack, Teams, Discord, and Telegram threads. | `awesome-agent-orchestrators.md` |
| **okou** | `okou-ai/okou` | `BSL-1.1` | TypeScript | Connects AI workflows across engineering, operations, and business tools. | `topic-ade.json` |
| **Heym** | `heymrun/heym` | `MIT + Commons Clause` | Python | Self-hosted runtime adds sub-agents, MCP, approval stops, and trace logs. | `awesome-agent-orchestrators.md`, `awesome-opencode.md`, `topic-coding-agent.json` |
| **humanlayer** | `humanlayer/humanlayer` | Deprecated | Orchestrator | Human-in-the-loop agent control; upstream marks codebase largely deprecated. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **Localix Studio** | `localixai/localix-studio` | `MIT` (archived) | TypeScript | Archived ADE repository superseded by Localix Code. | `topic-ade.json` |
| **sparkieade** | `0xryanlee/sparkieade` | Archived | ADE | Archived ADE repository moved off-GitHub to an external site. | `topic-ade.json` |

---

## Architectural Trade-offs and Limitations

* **Copyleft contamination risk:** `AGPL-3.0`, `GPL-3.0`, `LGPL-3.0`, and `MPL-2.0` violate Sharbh's clean-room `MIT` license allowlist.
* **Source-available restrictions:** `FSL-1.1`, `BUSL-1.1`, `BSL-1.1`, and Commons Clause riders prohibit commercial or open-source derivative reuse.
* **Maintenance end-of-life:** `humanlayer`, `localix-studio`, and `sparkieade` are deprecated or archived and carry unpatched dependency risk.
* **Legal boundary on prompts and schemas:** Sharbh may not copy templates, UI assets, or verbatim JSON schemas from quarantined repositories.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Notable

* Public UX ideas such as orphan-process hygiene (`cleannest`), hash-chained context logs (`sprawling-agents`), and blind three-reviewer gates (`loki-mode`) remain valid industry patterns.
* Cross-device session continuation (`tarobird`, `tlbx`, `Sesori`) highlights demand for unified desktop, web, and mobile control.

### Why Sharbh Disqualifies Every Entry

* **Strict `MIT` license boundary:** Sharbh excludes copyleft, source-available, and Commons Clause licenses to preserve unrestricted downstream adoption.
* **Supply-chain hygiene:** Deprecated and archived repos are disqualified so zero abandoned runtimes enter Sharbh's architecture.
* **Independent clean-room design:** Sharbh implements equivalent capabilities natively in `MIT` Rust (`srx-pty`, `srx-ledger`, `srx-verify`, `srx-hygiene`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Viral copyleft obligations or source-available commercial use traps.
* Unmaintained or deprecated upstream dependencies inside core workflows.
* Verbatim prompt, schema, or source reuse from incompatible repositories.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
