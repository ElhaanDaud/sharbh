# Copyleft, Source-Available, and Archived ADEs

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 92 quarantined repositories under copyleft, source-available, Commons Clause, deprecated, or archived status
* **Access & License:** Disqualified licenses (`AGPL-3.0`, `GPL-3.0`, `LGPL-3.0`, `MPL-2.0`, `FSL-1.1`, `BUSL-1.1`, `BSL-1.1`, Commons Clause) and archived repos
* **Language / Stack:** Rust, Go, TypeScript, C#, Dart, Swift, Python, and Electron/GPUI desktop or web apps
* **Sharbh Verdict:** **Disqualified**
* **Source / Distribution:** [kdlbs/kandev](https://github.com/kdlbs/kandev) | [RunMaestro/Maestro](https://github.com/RunMaestro/Maestro) | [simion/termic](https://github.com/simion/termic) | [cortexapps/engrams](https://github.com/cortexapps/engrams)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kdlbs/kandev` | SPDX `AGPL-3.0` | release `v0.109.0` | stars `1,316` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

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

### Hidden Flags, Environment Variables, and Wrappers

* **Strict quarantine scope:** Covers `92` ADE, orchestrator, and companion repositories rejected due to copyleft (`AGPL-3.0`, `GPL-3.0`, `LGPL-3.0`, `MPL-2.0`), source-available (`FSL-1.1`, `BUSL-1.1`, `BSL-1.1`, `Commons Clause`), or archived status.
* **Clean-room gap tracking:** Existing clean-room gap tables record observable functional ideas ONLY — zero source code, prompts, schemas, or UI assets enter Sharbh.
* **Archived repo risk:** Inactive upstream tools accumulate unpatched runtime and dependency CVEs while losing compatibility with modern `ACP v2` and `MCP` specs.
* **Disqualification enforcement:** CI license checks (`cargo-deny`) block excluded SPDX identifiers from entering Sharbh's `Cargo.lock` or release bundles.

---

## Core Concepts and Technical Mechanisms

This cluster quarantines 92 ADE and orchestrator repositories blocked by Sharbh's clean-room `MIT` license policy or inactive upstream status. Sharbh copies zero source code, prompts, schemas, or assets from any entry below.

```mermaid
flowchart LR
    Pool["92 Quarantined ADE Repositories"] --> Reason{"Exclusion Gate"}
    Reason --> Copyleft["Copyleft (AGPL / GPL / LGPL / MPL)"]
    Reason --> SrcAvail["Source-Available (FSL / BUSL / BSL / Commons)"]
    Reason --> Arch["Deprecated / Archived Upstream"]
    Copyleft --> Block["Blocked from Code / Prompt / Runtime Reuse"]
    SrcAvail --> Block
    Arch --> Block
    Block -. "Public UX study only" .-> Srx["Clean-Room MIT Sharbh"]
```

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
| **1code** | `21st-dev/1code` | `Apache-2.0 (archived)` | TypeScript | Orchestration layer for Claude Code and Codex. | `awesome-agent-orchestrators.md` (5,549 stars) |
| **Coworker** | `accomplish-ai/coworker` | `NOASSERTION / None` | Mixed | Open source AI coworker that lives on your desktop. Formerly accomplish. | `awesome-agent-orchestrators.md` (10,757 stars) |
| **Comma** | `AFK-surf/Comma` | `AGPL-3.0` | Elixir | Sessionless personal agent that breaks goals into tasks and keeps working through agentic loops across your computer, phone, and browser, with computer... | `awesome-agent-orchestrators.md` (845 stars) |
| **PandaCode** | `aicodeking/pandacode` | `MIT + attribution addendum` | Rust | Calm desktop workspace for coding agents, built with Tauri 2 on your OS webview; free, no account, no telemetry. MIT-based license requiring public... | `awesome-agent-orchestrators.md` (1,680 stars) |
| **Alchemist Coder** | `Alekla0126/alchemist-coder` | `AGPL-3.0` | TypeScript | Desktop app that shows each agent and every subagent it spawns as a live tree, runs up to four agents on one approved plan in separate Git worktrees... | `awesome-agent-orchestrators.md` (12 stars) |
| **kwant** | `alexsergivan/kwant` | `AGPL-3.0` | Rust | Self-hosted team of AI bots in one binary, with separate spaces for work and home, @mention handoffs between bots, approvals, and scheduled routines... | `awesome-agent-orchestrators.md` (724 stars) |
| **Claude Command Center (CCC)** | `amirfish1/ccc` | `FSL-1.1-MIT` | Python | Local dashboard for spawning, monitoring, and resuming sessions across Claude Code, Codex, Cursor, Antigravity, and Kilo Code. | `awesome-agent-orchestrators.md` (237 stars) |
| **Vigil** | `butterlatte-zhang/vigil` | `GPL-3.0` | Swift | Native macOS terminal where a manager agent runs the tree — spawning workers and sub-managers, detail flowing down, summaries rolling up — while every... | `awesome-agent-orchestrators.md` (26 stars) |
| **Garcon** | `cfal/garcon` | `GPL-3.0` | Rust | Self-hosted browser and mobile workspace with diff review, Git/PR workflows, mobile approvals, scheduling, and cross-agent transfers. Seven CLI agents. | `awesome-agent-orchestrators.md` (111 stars) |
| **ateam** | `clawnify/ateam` | `GPL-3.0-or-later + commercial` | TypeScript | macOS and iPhone app orchestrating Claude Code, OpenCode, and Codex crews, each isolated in its own git worktree. | `awesome-agent-orchestrators.md` (21 stars) |
| **xum** | `coder/xum` | `AGPL-3.0` | TypeScript | Desktop app for isolated, parallel agentic development. | `awesome-agent-orchestrators.md` (2,090 stars) |
| **diri** | `cristicretu/diri` | `AGPL-3.0` | Odin | Native macOS app running Claude Code, Codex, Cursor, Gemini, and shells in parallel across git worktrees or remote hosts, with live status, session... | `awesome-agent-orchestrators.md` (627 stars) |
| **handoff** | `dazuiba/handoff` | `NOASSERTION / None` | Python | Delegates a task to DeepSeek, Codex, or Claude from inside your current Claude Code or Codex session, returning the result automatically. | `awesome-agent-orchestrators.md` (101 stars) |
| **lorca** | `egoist/lorca` | `GPL-3.0` | Rust | E2E-encrypted personal agent chat: create bots, talk 1:1 or in group chats, and let them hand work to each other. Rust CLI, native macOS client, and... | `awesome-agent-orchestrators.md` (396 stars) |
| **Waku** | `egoist/waku` | `GPL-3.0` | Rust | Native macOS desktop app for working with local coding agents, keeping projects, sessions, and transcripts on your machine. Supports Amp, Claude Code... | `awesome-agent-orchestrators.md` (1,638 stars) |
| **kanzo** | `emanuele-em/kanzo` | `AGPL-3.0` | Rust | Self-hosted kanban for humans and agents: a browser board and an MCP server in one 4 MB binary, so you and your coding agents work on the same tasks... | `awesome-agent-orchestrators.md` (1,506 stars) |
| **gnap** | `farol-team/gnap` | `MIT (resting)` | Mixed | Git-native agent protocol coordinating agents through a shared repo as a task board, with no orchestrator process. | `awesome-agent-orchestrators.md` (89 stars) |
| **Antumi** | `flyhero/antumi` | `AGPL-3.0` | TypeScript | Multi-agent workbench for Claude Code, Codex, Cursor and more: see your quota, keep working when it runs out, run tasks in parallel, and let agents... | `awesome-agent-orchestrators.md` (1,342 stars) |
| **clawe** | `getclawe/clawe` | `AGPL-3.0 (resting)` | TypeScript | Multi-agent coordination system: think Trello for OpenClaw agents. | `awesome-agent-orchestrators.md` (747 stars) |
| **OmegaStar** | `itsfutsy/OmegaStar` | `AGPL-3.0` | Rust | Desktop app that runs Claude Code agents as a team of employees, with roles, an org chart, schedules and one Inbox for decisions. | `awesome-agent-orchestrators.md` (21 stars) |
| **taOS** | `jaylfc/taOS` | `AGPL-3.0` | Python | Self-hosted AI agent OS where memory, conversations, agents, and files live on hardware you own, offline by default with cloud by choice, including... | `awesome-agent-orchestrators.md` (628 stars) |
| **Yardsort** | `joaoh82/yardsort` | `GPL-3.0` | Rust | Cross-platform Tauri desktop app giving each task its own git worktree and real terminal, with live per-file diffs, agent hand-offs, YAML workflows... | `awesome-agent-orchestrators.md` (15 stars) |
| **Kangentic** | `Kangentic/kangentic` | `AGPL-3.0` | TypeScript | Desktop Kanban board whose columns start coding agents, each task in its own git worktree, with column automations and workflows of linked tasks... | `awesome-agent-orchestrators.md` (168 stars) |
| **Alethe** | `Kc1t/alethe-agents` | `AGPL-3.0` | TypeScript | Local-first desktop workspace where agents and shells run as real PTYs in split panes and custom grids across projects, surviving pane close and app... | `awesome-agent-orchestrators.md` (1,293 stars) |
| **assistant** | `kcosr/assistant` | `NOASSERTION / None` | TypeScript | Panel-based assistant whose plugins share one workspace of notes, lists, and objects. | `awesome-agent-orchestrators.md` (92 stars) |
| **Overlay** | `LayerNorm/overlay` | `BSL-1.1` | TypeScript | Open-source workspace where humans and agents share context — knowledge, files, memory, connected apps — so you delegate repeatable work to agents... | `awesome-agent-orchestrators.md` (206 stars) |
| **lettabot** | `letta-ai/lettabot` | `Apache-2.0 (archived)` | TypeScript | Personal assistant that remembers everything. | `awesome-agent-orchestrators.md` (328 stars) |
| **Loopyard** | `loopyard/loopyard` | `GPL-3.0` | Elixir | Multiplayer software factory for Claude Code: run several agents on several Claude accounts from a phone or desktop browser, and when an account runs... | `awesome-agent-orchestrators.md` (87 stars) |
| **opengoat** | `marian2js/opengoat` | `MIT (resting)` | TypeScript | Build organizations of OpenClaw agents coordinating across Codex, Claude Code, Cursor, and OpenCode. | `awesome-agent-orchestrators.md` (434 stars) |
| **mercury** | `Michaelliv/mercury` | `NOASSERTION / None (archived)` | TypeScript | Personal AI assistant that lives where you chat. | `awesome-agent-orchestrators.md` (143 stars) |
| **wreckit** | `mikehostetler/wreckit` | `MIT (resting)` | Elixir | Run the Ralph Wiggum loop over your roadmap. | `awesome-agent-orchestrators.md` (129 stars) |
| **cashclaw** | `moltlaunch/cashclaw` | `MIT (resting)` | TypeScript | An autonomous agent that takes work, does work, gets paid, and gets better at it. | `awesome-agent-orchestrators.md` (1,232 stars) |
| **OpenAgents** | `OpenAgentsInc/openagents` | `MITNC-1.0 (MIT + NO CLAUDE)` | TypeScript | Open coding agents and apps across desktop, web, iOS, Android, and CLI - own, inspect, self-host, and extend them, built on the Coax runtime and an... | `awesome-agent-orchestrators.md` (502 stars) |
| **openswarm** | `openswarm-ai/openswarm` | `Proprietary / All Rights Reserved` | JavaScript | Local mission-control center for launching, monitoring, approving, and coordinating multiple AI agents in parallel. | `awesome-agent-orchestrators.md` (824 stars) |
| **OpenTandem** | `opentandem/opentandem` | `AGPL-3.0` | JavaScript | Web and mobile workspace that connects the computers you run agents on, so you can start, switch, and follow tasks from your phone. Claude Code, Codex... | `awesome-agent-orchestrators.md` (28 stars) |
| **Ouijit** | `ouijit/ouijit` | `AGPL-3.0` | TypeScript | Kanban board and terminals wired together by lifecycle hooks, scripts, and a session-aware CLI, so a task runs by hand, on a script, or delegated to... | `awesome-agent-orchestrators.md` (185 stars) |
| **constellagent** | `owengretzinger/constellagent` | `NOASSERTION / None` | TypeScript | macOS app giving each agent its own terminal, editor, and git worktree in a single window. | `awesome-agent-orchestrators.md` (217 stars) |
| **Noodle** | `pdparchitect/noodle` | `FSL-1.1-ALv2` | Swift | Personal AI agents for Mac, iPhone and iPad: give an agent a task or bring several into a group toward a shared goal, each with its own workspace... | `awesome-agent-orchestrators.md` (397 stars) |
| **swarm-protocol** | `phuryn/swarm-protocol` | `MIT (resting)` | TypeScript | Headless coordination over MCP: claim work, detect file conflicts, heartbeat, and hand off across sessions. | `awesome-agent-orchestrators.md` (57 stars) |
| **Pragma** | `pragma-sh/pragma` | `AGPL-3.0` | TypeScript | Native desktop app running agent teams in parallel worktrees, each with its own branch and GPU-accelerated terminals, with a task board from prompt to... | `awesome-agent-orchestrators.md` (29 stars) |
| **muxel** | `ProjectHax/muxel` | `GPL-3.0` | Rust | GPU-accelerated native desktop multiplexer (not a TUI) where every pane embeds a real terminal running a coding agent, with first-class git worktrees... | `awesome-agent-orchestrators.md` (52 stars) |
| **Thencee** | `quaylabshq/thencee` | `GPL-3.0` | Rust | Multiplayer macOS app for AI coding tools: share project context, memories, skills, plans, and live coding sessions across your team. | `awesome-agent-orchestrators.md` (69 stars) |
| **AGX** | `ramarlina/agx` | `NOASSERTION / None` | TypeScript | Wake-work-sleep checkpointing keeps a persistent agent team on long objectives, with human gates between cycles. | `awesome-agent-orchestrators.md` (35 stars) |
| **Reemoat** | `rends-east/reemoat` | `AGPL-3.0` | TypeScript | Self-hosted remote control for any coding agent: run coding agents on your own machines and supervise them from anywhere, end-to-end encrypted. | `awesome-agent-orchestrators.md` (38 stars) |
| **openfang** | `RightNow-AI/openfang` | `Apache-2.0 (archived)` | Rust | Open-source agent operating system. | `awesome-agent-orchestrators.md` (18,303 stars) |
| **KanVibe** | `rookedsysc/kanvibe` | `AGPL-3.0` | TypeScript | Keyboard-first desktop Kanban workspace for AI coding agents with embedded terminals, git worktrees, and hook-driven task tracking. AGPL. | `awesome-agent-orchestrators.md` (157 stars) |
| **agent-kanban** | `saltbo/agent-kanban` | `FSL-1.1-ALv2` | TypeScript | Leader-worker task board with cryptographic agent identity. Claude Code, Codex, Gemini CLI. | `awesome-agent-orchestrators.md` (510 stars) |
| **automata** | `sentientwave/automata` | `SentientWave Community Source 1.0` | Elixir | Matrix-native workspace where Temporal-backed durable workflows survive restarts and keep long tasks moving. | `awesome-agent-orchestrators.md` (114 stars) |
| **antfarm** | `snarktank/antfarm` | `MIT (resting)` | TypeScript | Build your agent team in OpenClaw with one command. | `awesome-agent-orchestrators.md` (2,498 stars) |
| **orc** | `spencermarx/orc` | `NOASSERTION / None (resting)` | Shell | Lightweight framework that piggybacks your existing CLI setup for planning, task decomposition, worktrees, and review. | `awesome-agent-orchestrators.md` (29 stars) |
| **Infantry AI** | `SuperiorSoft-LLC/infantry-ai` | `Mixed Apache-2.0 + restricted core` | Kotlin | The Eclipse of agent orchestrators: a visual command post where every agent has its own role, live status, and Git branch, picks up work from a shared... | `awesome-agent-orchestrators.md` (12 stars) |
| **zuse** | `swarajbachu/zuse` | `AGPL-3.0` | TypeScript | Chat-first desktop app wrapping Claude Code, Codex, Grok, Gemini, Cursor, and OpenCode in persistent sessions. macOS and Linux. | `awesome-agent-orchestrators.md` (252 stars) |
| **openkanban** | `TechDufus/openkanban` | `AGPL-3.0` | Go | Kanban board for orchestrating coding agents, rendered entirely in the terminal. | `awesome-agent-orchestrators.md` (161 stars) |
| **Trina AX** | `trina-app/trina-ax` | `AGPL-3.0` | TypeScript | Self-hosted team web workspace that runs Claude Code and Codex for everyone on a company server, with shared files and skills and every file the AI... | `awesome-agent-orchestrators.md` (526 stars) |
| **Vicoa** | `vicoa-ai/vicoa` | `AGPL-3.0` | Python | Agentic IDE and AI orchestrator for running a team of coding agents from desktop, web, or mobile, with real-time sync, parallel git worktrees, and push... | `awesome-agent-orchestrators.md` (565 stars) |
| **aizen** | `vivy-company/aizen` | `GPL-3.0` | Swift | macOS workspace that organizes worktrees, environments, and agent sessions per project. | `awesome-agent-orchestrators.md` (313 stars) |
| **agent-qa** | `vostride/agent-qa` | `FSL-1.1-ALv2` | TypeScript | Runs natural-language web and mobile test suites through a self-healing execution loop, persists memory between runs, and exposes a dashboard, CLI, MCP... | `awesome-agent-orchestrators.md` (843 stars) |
| **herduck** | `wenhanweime/herduck` | `AGPL-3.0-or-later + commercial` | Rust | Terminal app derived from Herdr: keeps its agent panes and adds a Work view that groups the Claude Code, Codex, OpenCode, and Pi sessions behind one... | `awesome-agent-orchestrators.md` (18 stars) |
| **babyagi3** | `yoheinakajima/babyagi3` | `MIT (resting)` | Python | A minimal AI agent you configure once, then run through natural language. | `awesome-agent-orchestrators.md` (129 stars) |
| **subtask** | `zippoxer/subtask` | `MIT (archived)` | Go | Claude Skill that runs your tasks through subagents in git worktrees. | `awesome-agent-orchestrators.md` (338 stars) |

---

## Release Notes and Feature Evolution

* **Continuous quarantine intake (`2026-12-20`):** Tracks `92` copyleft (`AGPL`/`GPL`/`LGPL`/`MPL`), source-available (`FSL`/`BUSL`/`BSL`/`Commons Clause`), and archived/deprecated ADE repositories.
* **Clean-room gap ledger:** Maps `15` observable public UX capabilities across all `92` tools directly to Sharbh `MIT` specs (`Covered`, `Partial`, `Gap`) with `0%` copied code, prompts, or assets.

---

## Application Settings, Keybindings, and Configuration Schema

| Policy Control | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cargo-deny` SPDX gate | CI / Build | Blocks `AGPL`/`GPL`/`LGPL`/`MPL`/`FSL`/`BUSL`/`BSL` | Mandatory `srx-supply` gate |
| Source-available rider check | Legal | Flags `Commons Clause`, `MITNC-1.0`, custom riders | Automated compliance review |
| Archived-repo freeze filter | Intake | Rejects unmaintained/deprecated upstreams | Active `Foundation` allowlist |
| Clean-room gap table | Architecture | Tracks `15` public UX capabilities | Owned crates in `specs/*.md` |

---

## Developer Workflow Analysis

1. **Screen incoming ADE:** Reviewer checks SPDX license, custom riders, and push cadence before adding a repo to Sharbh tracking.
2. **Quarantine entry:** Non-permissive or archived tools land in this `92`-entry umbrella table strictly for clean-room awareness.
3. **Map public UX gap:** Architect records unique observable behavior (`Focus`/`Grid`/`Canvas`, `srx gc`, quota spillover, etc.) in the spec gap table.
4. **Build pure-Rust `MIT`:** Engineers implement equivalent features cleanly inside `srx-pty`, `srx-kernel`, `srx-store`, `srx-verify`, `srx-collab`, `srx-ui`, and `srx-mobile`.

---

## Empirical Metrics and Benchmarks

* **Quarantine volume:** `92` cataloged repositories represent a major share of excluded non-permissive ADE/orchestrator projects tracked for clean-room awareness.
* **Reuse ratio:** `0%` source code, prompt, schema, or asset reuse permitted inside Sharbh.
* **Gap-analysis completeness:** Clean-room gap entries inside this dossier map high-level observable workflows back to Sharbh `MIT` equivalents (`Unmeasured` feature parity deltas).

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft viral risk (`AGPL-3.0`, `GPL-3.0`):** Linking, vendoring, or copying code would compromise Sharbh's permissive `MIT` core license.
* **Commercial source-available traps (pain point):** `FSL`, `BUSL`, `BSL`, and `Commons Clause` terms restrict competing developer tools and enterprise redistribution.
* **Unmaintained archive hazards (pain point):** Archived repositories retain unpatched CVEs in bundled Electron, Node.js, Python, and Go dependencies.
* **Audit boundary necessity:** Maintaining an explicit quarantine register prevents accidental AI-assisted code or prompt copying during implementation.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Comprehensive `92`-repo clean-room quarantine register; `15`-row feature-to-spec gap ledger covering `srx gc`, Focus/Grid/Canvas, quota spillover, and mobile approvals. |
| **Weaknesses** | Every entry fails Sharbh's `MIT` allowlist (copyleft, source-available, custom riders, or archived)—`0%` reusable code, prompts, or schemas. |
| **Opportunities** | Implementing high-value public UX ideas cleanly in pure `MIT` Rust (`srx-pty`, `srx-kernel`, `srx-ui`, `srx-llm`, `srx-mobile`, `srx-collab`). |
| **Threats** | Accidental license contamination across `92` tracked repos (especially custom riders like `MITNC-1.0` or attribution addendums) and unpatched archived CVEs. |

### Strategic Takeaways

* **SO:** Track and close all `15` public-UX gaps cleanly inside Sharbh `MIT` specs (`FF-SUP-003`).
* **WO:** Automate SPDX + rider screening in `srx-supply` / `cargo-deny` so zero quarantined code or prompts enter `Cargo.lock`.
* **ST:** Keep `0%` source, prompt, template, schema, and asset reuse across all `92` entries (`ADR-0001`, `ADR-0006`).
* **WT:** Never rely on archived/deprecated upstreams even when originally `MIT`-licensed.

---

## Competitive Positioning and TCO

| Dimension | `92` Quarantined ADEs | Archived `MIT` Repos | `Sharbh` Clean-Room `MIT` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Copyleft / `FSL` / `BSL` / `BUSL` | Archived `MIT` | `MIT` core (`$0`) | Pure allowlist |
| **Reuse Ratio** | `0%` blocked | `0%` unmaintained | `100%` clean-room owned | Zero legal debt |
| **Offline / Air-Gap** | Mixed desktop/web/cloud | Static/frozen | Full `AirgapLocal` default | Local-first |
| **Legal Audit Cost** | High rider review burden | High CVE patch risk | Automated `cargo-deny` CI | Low TCO |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in roadmap | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Compliance Lead** | Screen `92` ADEs for viral licenses. | Hidden riders (`MITNC-1.0`, `Commons`). | Zero; automated quarantine gate. | `srx-supply` + `cargo-deny`. |
| **Product Architect** | Prioritize missing multi-agent UX. | Ideas scattered across `92` repos. | Zero; consolidated `15`-row ledger. | Clean-room spec roadmap. |
| **Security Engineer** | Keep archived CVEs out of builds. | Dead Electron/Node/Python forks. | Zero; excluded from runtime. | Maintained pure-Rust core. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rebranded fork bypasses quarantine list. | Repo URL tracking. | GitHub repo-ID + SPDX pinning. |
| **Tampering** | Verbatim prompt/schema copied into `srx`. | Explicit quarantine banner. | Clean-room PR review enforcement. |
| **Repudiation** | Disputed license review of custom rider. | Per-entry license column. | Signed `srx-audit.db` / commit log. |
| **Information Disclosure** | Quarantined cloud relay exposes prompts. | Excluded from runtime. | `iroh` E2E encrypted `srx-relay`. |
| **Denial of Service** | Leaked orphan MCP/worktree/port clutter. | `srx gc` planned gap item. | Implement `srx gc` reaper in `srx-flow`. |
| **Elevation of Privilege** | Archived dependency CVE exploited locally. | Zero runtime linkage. | Maintained pure-Rust stack only. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Copyleft/rider code enters `MIT` core** | Critical | Low | Legal compliance breach | `cargo-deny` / audit | Reject PR; enforce clean-room split. |
| **Custom rider missed (`MITNC-1.0`)** | High | Medium | Unexpected use restriction | Manual rider check | Flag custom terms explicitly in table. |
| **Unpatched CVE in archived ADE repo** | High | High | Host compromise if run | Archive flag | Maintain pure-Rust active stack. |
| **Prompt/UI asset copied via AI agent** | High | Medium | Copyright infringement | Review / audit | Re-author strictly from Sharbh specs. |
| **Orphan worktree/port resource leak** | Low | High | Occupied disk/ports | `srx gc` check | Ship `srx gc` reaper per gap ledger. |

---

## Architectural Trade-offs and Limitations

* **Copyleft contamination risk:** `AGPL-3.0`, `GPL-3.0`, `LGPL-3.0`, and `MPL-2.0` violate Sharbh's clean-room `MIT` license allowlist.
* **Source-available restrictions:** `FSL-1.1`, `BUSL-1.1`, `BSL-1.1`, and Commons Clause riders prohibit commercial or open-source derivative reuse.
* **Maintenance end-of-life:** `humanlayer`, `localix-studio`, and `sparkieade` are deprecated or archived and carry unpatched dependency risk.
* **Legal boundary on prompts and schemas:** Sharbh may not copy templates, UI assets, or verbatim JSON schemas from quarantined repositories.

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and small teams evaluate desktop orchestrators, Kanban worktree boards, and mobile agent relays (`kandev`, `Maestro`, `Termic`, `tlbx`, `Waku`). Commercial platform teams avoid these tools due to copyleft and custom rider terms. |
| **Positioning & Messaging** | Quarantined entries market multi-agent worktree GUIs, Kanban task boards, and mobile approval loops. Source-available tools (`FSL`, `BUSL`, `BSL`, `Commons Clause`) position open code visibility alongside anti-competitor guardrails. |
| **Distribution & Acquisition Channels** | Tools spread organically through GitHub topic feeds, `awesome-agent-orchestrators.md` lists, and high-star viral launches (`openfang` `18,303` stars, `coworker` `10,757` stars, `1code` `5,549` stars). Self-hosted containers and desktop binaries bypass enterprise procurement. |
| **Pricing, Packaging & Monetization** | Copyleft tools ship free under `AGPL-3.0` or `GPL-3.0` with dual commercial exceptions (`ateam`, `herduck`). Source-available and `Commons Clause` entries gate commercial SaaS hosting behind `Undisclosed` vendor licenses. |
| **Sales Motion & Adoption Loop** | Developers install desktop apps (`Tauri`, `Electron`, `Swift`, `GPUI`) or browser boards and wrap local `Claude Code`, `Codex`, or `OpenCode` CLIs. Teams hit legal walls once they embed or host workflows for external users. |
| **Ecosystem, Partnerships & Moats** | Community interest clusters around niche UX hooks (`cleannest` orphan reapers, `matou` fork DAGs, `gnap` Git boards, `Agentbox` quiet alerts). Fragmentation across `92` single-author repos prevents durable ecosystem moats. |
| **Retention, Expansion & Risks** | Retention drops when maintainers archive projects (`openfang`, `1code`, `humanlayer`, `lettabot`) or leave stale Electron/Node CVEs unpatched. Viral `AGPL-3.0` network clauses and custom riders (`MITNC-1.0`) block downstream `MIT` adoption. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Remove legal viral risk, custom riders (`MITNC-1.0`, `Commons Clause`), and archived-repo CVE exposure across all `92` quarantined tools (`ADR-0001`, `ADR-0006`).
* **Migration path to `MIT` pure-Rust crates:** Rebuild the `15` tracked public UX capabilities cleanly from Sharbh specs (`FF-SUP-003`) inside `srx-pty`, `srx-kernel`, `srx-ui`, `srx-llm`, `srx-verify`, `srx-collab`, and `srx-mobile`, plus `srx gc`.
* **Auditability & governance counter-messaging:** Enforce automated `srx-supply` and `cargo-deny` SPDX gates in CI with `0%` borrowed code, prompts, or templates, and ship commercial-safe `MIT` binaries.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Notable

Sharbh studies public observable UX and unique feature concepts across all 92 quarantined ADEs for clean-room `MIT` pure-Rust implementation inside `srx`. Zero source code, prompts, templates, assets, or verbatim schemas are copied.

* **Orphan-process and worktree hygiene:** Reaps leaked MCP processes, stale Git worktrees, and occupied local ports cleanly (observed in `cleannest`; target: `srx-kernel`, `srx-pty`, `srx-flow`).
* **Hash-chained offline-verifiable context logs:** Chains transcript and context events cryptographically for offline audit replay (observed in `sprawling-agents`; target: `srx-store`, `srx-audit.db`, `srx-verify`).
* **KV-cache prefix tuning and session fork DAGs:** Tunes prompt-cache reuse and lets users branch conversations into visual fork DAGs (observed in `matou`; target: `srx-llm`, `srx-ui`, `srx-kernel`).
* **Multi-view Focus, Grid, and Canvas layouts with one decision Inbox:** Switches terminal panes across Focus, Grid, and Spatial Canvas views while routing approvals into one Inbox (observed in `Novadeck`, `OmegaStar`, `herduck`; target: `srx-ui`, `srx-kit`).
* **Exception-only zero-noise notifications:** Alerts users only when a task completes, fails, or blocks on a gate (observed in `Agentbox`; target: `srx-kernel`, `srx-ui`, `srx-mobile`).
* **Cross-device encrypted PTY continuation and voice approvals:** Keeps live PTY sessions reachable from mobile/web clients with E2E-encrypted approval replies and voice responses (observed in `tarobird`, `tlbx`, `Sesori`, `ADE`, `Garcon`, `OpenTandem`, `Reemoat`; target: `srx-mobile`, `srx-relay`, `srx-pty`, `srx-voice`).
* **Multi-account quota telemetry and automatic rate-limit spillover:** Shows remaining provider quota and shifts work automatically when one account hits rate limits (observed in `Antumi`, `Loopyard`; target: `srx-llm`, `features/auth.md`).
* **Live subagent hierarchy tree with rolled-up summaries:** Renders spawned subagents as a live tree with detail drill-down and parent status rollups (observed in `Alchemist Coder`, `Vigil`; target: `srx-ui`, `srx-tui`, `srx-kernel`).
* **Git-native orchestrator-less Kanban task boards:** Uses repository files for claiming, conflict checks, heartbeats, and hook-driven column transitions without a central server (observed in `gnap`, `swarm-protocol`, `kanzo`, `Kangentic`, `Ouijit`; target: `features/plan.md`, `srx-kernel`, `srx-vcs`).
* **Cryptographic per-agent signing identity:** Binds task-board claims and handoff artifacts to signed agent identities (observed in `agent-kanban`; target: `srx-policy`, `srx-kernel`, `srx-vcs`).
* **Durable wake-work-sleep checkpoint cycles:** Resumes overnight issue loops safely across restarts with human approval gates between cycles (observed in `AGX`, `automata`, `ralphy`, `Comma`, `Maestro`; target: `srx-kernel`, `HolisticCheckpoint`, `srx-dream`).
* **Blind multi-reviewer diff gates and second-model review:** Splits work across worktrees and routes combined diffs through independent cold reviewers (observed in `loki-mode`, `Tivano`; target: `srx-verify`, `EGM`, `Refinery`).
* **Chat-platform thread bridges and bot-to-bot handoffs:** Connects coding agents to Slack, Teams, Discord, and Telegram threads with E2E `@mention` delegation (observed in `Switch`, `kwant`, `lorca`, `codex-host`, `handoff`; target: `srx-bots`, `srx-agent`).
* **Self-healing web and mobile QA loops:** Runs natural-language UI test suites with persistent regression memory across runs (observed in `agent-qa`; target: `srx-drive`, `srx-webview`, `srx-verify`).
* **Multiplayer team context and live-session sync:** Shares project context, memories, skills, plans, and live sessions across team members (observed in `Thencee`, `Trina AX`, `Overlay`; target: `srx-collab`, `srx-index`).

### Clean-Room Feature-to-Spec Gap Analysis

| Capability | Observed In (Public UX Only) | Sharbh Status | Owner Crate and Spec | Clean-Room Implementation Plan |
| :--- | :--- | :--- | :--- | :--- |
| Orphan MCP, stale worktree, and leaked port reaper | `cleannest` | **Gap** | `srx-kernel`, `srx-pty`, `srx-flow` ([specs/kernel.md](../../specs/kernel.md)) | Add `srx gc` reaper checking PID liveness, worktree refs, and bound local sockets. |
| Hash-chained offline-verifiable context logs | `sprawling-agents` | **Covered** | `srx-store`, `srx-verify` ([specs/kernel.md](../../specs/kernel.md)) | Keep `srx-audit.db` append-only with hash-chained event records and offline check CLI. |
| KV-cache prefix tuning and visual session fork DAG | `matou` | **Gap** | `srx-llm`, `srx-ui`, `srx-kernel` ([specs/agent.md](../../specs/agent.md)) | Expose cache-prefix stability hints and render branched session history as a DAG view. |
| Focus, Grid, and Spatial Canvas views with one Inbox | `Novadeck`, `OmegaStar`, `herduck` | **Gap** | `srx-ui`, `srx-kit` ([specs/surfaces.md](../../specs/surfaces.md)) | Add layout switcher presets and route all approval gates into one unified Inbox pane. |
| Exception-only zero-noise notifications | `Agentbox` | **Gap** | `srx-kernel`, `srx-ui`, `srx-mobile` ([specs/surfaces.md](../../specs/surfaces.md)) | Add quiet-default alert policy emitting notifications only on done, fail, or blocked states. |
| Cross-device encrypted PTY and voice approvals | `tarobird`, `tlbx`, `Sesori`, `ADE`, `Garcon`, `OpenTandem`, `Reemoat` | **Partial** | `srx-mobile`, `srx-relay`, `srx-pty`, `srx-voice` ([specs/collab.md](../../specs/collab.md)) | Keep live PTY attach over `iroh` relays and add `v0.4.0` voice approval replies. |
| Multi-account quota telemetry and rate-limit spillover | `Antumi`, `Loopyard` | **Gap** | `srx-llm` ([features/auth.md](../../features/auth.md)) | Track remaining quota per provider account and spill queued tasks on HTTP `429`. |
| Live subagent hierarchy tree with rolled-up summaries | `Alchemist Coder`, `Vigil` | **Gap** | `srx-ui`, `srx-tui`, `srx-kernel` ([specs/surfaces.md](../../specs/surfaces.md)) | Render spawned workers as a collapsible tree showing concise parent rollup lines. |
| Git-native orchestrator-less Kanban task boards | `gnap`, `swarm-protocol`, `kanzo`, `Kangentic`, `Ouijit` | **Covered** | `srx-kernel`, `srx-vcs` ([features/plan.md](../../features/plan.md)) | Use Markdown plus Mermaid tasks in Git with single-active-lease claiming and hooks. |
| Cryptographic per-agent signing identity | `agent-kanban` | **Partial** | `srx-policy`, `srx-kernel`, `srx-vcs` ([specs/sandbox.md](../../specs/sandbox.md)) | Bind task claims and handoff receipts to per-agent keys under `srx-policy`. |
| Durable wake-work-sleep checkpoint cycles | `AGX`, `automata`, `ralphy`, `Comma`, `Maestro` | **Covered** | `srx-kernel`, `srx-dream` ([specs/kernel.md](../../specs/kernel.md)) | Persist `HolisticCheckpoint` state across restarts with human approval gates between waves. |
| Blind multi-reviewer diff gates and second-model review | `loki-mode`, `Tivano` | **Covered** | `srx-verify`, `Refinery` ([specs/verify.md](../../specs/verify.md)) | Run cold-context parallel reviewers and deterministic gates before Refinery integration. |
| Chat-platform thread bridges and bot handoffs | `Switch`, `kwant`, `lorca`, `codex-host`, `handoff` | **Partial** | `srx-bots`, `srx-agent` ([specs/agent.md](../../specs/agent.md)) | Ship isolated `v0.2.0` `srx-bots` webhook adapters with signed `@mention` task routing. |
| Self-healing web and mobile QA loops | `agent-qa` | **Gap** | `srx-drive`, `srx-webview`, `srx-verify` ([specs/surfaces.md](../../specs/surfaces.md)) | Add persistent selector-free regression scripts replayed inside `srx-drive` after UI edits. |
| Multiplayer team context and live-session sync | `Thencee`, `Trina AX`, `Overlay` | **Partial** | `srx-collab`, `srx-index` ([specs/collab.md](../../specs/collab.md)) | Sync shared plans, notes, and live sessions over `loro` CRDT and `iroh` P2P peers. |

### How Sharbh Outperforms or Uses This

* **Strict `MIT` license boundary:** Sharbh disqualifies source, prompt, template, schema, and runtime linkage from copyleft, source-available, and Commons Clause repositories while keeping full clean-room functional research rights (`ADR-0001`, `ADR-0006`).
* **Supply-chain hygiene:** Deprecated and archived repos are disqualified so zero abandoned runtimes enter Sharbh's architecture (`ADR-0003`, `ADR-0005`).
* **Independent clean-room design:** Sharbh implements equivalent capabilities natively in `MIT` Rust across `srx-pty`, `srx-kernel`, `srx-store`, `srx-verify`, `srx-collab`, `srx-ui`, and `srx-mobile` (`ADR-0002`, `ADR-0004`, `ADR-0007`, `ADR-0008`, `FF-SUP-003`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Viral copyleft obligations or source-available commercial use traps.
* Unmaintained or deprecated upstream dependencies inside core workflows.
* Verbatim prompt, schema, or source reuse from incompatible repositories.

---

## Primary Sources

* [kdlbs/kandev](https://github.com/kdlbs/kandev)
* [cloveric/tarobird](https://github.com/cloveric/tarobird)
* [cortexapps/engrams](https://github.com/cortexapps/engrams)
* [simion/termic](https://github.com/simion/termic)
* [RunMaestro/Maestro](https://github.com/RunMaestro/Maestro)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
