# Worktree-Centric ADEs and Mobile Remote Bridges

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 107 desktop worktree ADEs, multi-account hubs, and mobile/chat remote-control bridges
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** TypeScript (Electron/Tauri/Web), Swift, Rust, Go, C# (.NET/Avalonia), Dart, Java, and chat bots
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [penso/arbor](https://github.com/penso/arbor) | [dimillian/codexmonitor](https://github.com/dimillian/codexmonitor) | [pungme/superagent-desktop](https://github.com/pungme/superagent-desktop) | [sahithvibudhi/vibe-tree](https://github.com/sahithvibudhi/vibe-tree)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `penso/arbor` | SPDX `MIT` | release `20260316.01` | stars `842` | pushed `2026-12-11` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Several tools expose launch helpers or headless hosts beside desktop apps. |
| **TUI** | Minimal | `kun` and a few host tools include optional TUI modes. |
| **Desktop GUI** | Strong | Desktop worktree managers form the core of this 107-repo cluster. |
| **IDE** | Minimal | Most entries add diff viewers and file previews rather than full LSP editors. |
| **Web** | Partial | `vibe-tree`, `jean`, `kite`, `imcodes`, `multicc`, and `moonfold` offer web UIs. |
| **Mobile** | Strong | Over fifteen entries ship phone companions, QR pairing, or chat bridges. |
| **Tablet** | Minimal | `sozoro` names iPad explicitly; other tablet views rely on responsive web UIs. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Desktop worktree cockpits:** Apps such as `arbor`, `codexmonitor`, and `vibe-tree` bind one linked Git worktree to each agent session with integrated terminal, diff, and PR views.
* **Multi-account switching hubs:** Desktop wrappers expose account selectors and rate-limit indicators to keep coding CLIs running across personal and work credentials.
* **Mobile/chat remote bridges:** Companion bots relay terminal approvals, screenshots, and status pings over Telegram, Discord, Slack, or mobile apps.
* **Runtime sprawl:** Entries span Electron, Tauri, Swift, Rust, Go, C# (.NET/Avalonia), Dart, and Java stacks with uneven cross-OS parity.

---

## Core Concepts and Technical Mechanisms

This cluster groups 107 desktop worktree orchestrators, mobile-first ADEs, and chat remote bridges. Every entry informs Sharbh's clean-room CoW worktree engine, cross-device `iroh` control plane, and `srx-ui` shell.

```mermaid
flowchart LR
    User["Desktop / Mobile / Chat Client"] --> Hub["Worktree ADE Hub (107 Tools)"]
    Hub --> Wt1["Git Worktree A + PTY"]
    Hub --> Wt2["Git Worktree B + PTY"]
    Hub --> Diff["Integrated Diff & PR Panel"]
    Hub --> Relay["Optional Chat / Mobile Relay"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Arbor** | `penso/arbor` | `MIT` (`ARCHIVED`) | Desktop | Native desktop wrapper focused strictly on worktrees, terminals, and diffs (`20260316.01`, `842` stars). | `awesome-ade.md` |
| **CodexMonitor** | `dimillian/codexmonitor` | Unstated | Desktop | Monitors multiple local Codex workspaces; last commit noted as 2026-03. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Superagent** | `pungme/superagent-desktop` | `MIT` | TypeScript | macOS app adds a real browser, iOS Simulator control, and phone monitor. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **wmux** | `openwong2kim/wmux` | `MIT` | TypeScript | macOS and Windows app adds worktree fan-out, fleet board, and phone app. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **vibe-tree** | `sahithvibudhi/vibe-tree` | `MIT` | TypeScript | Assigns one Git worktree per agent across desktop, web, and CLI clients. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **lpm** | `gug007/lpm` | `MIT` | TypeScript | Starts local services beside worktree agents with attention tags and schedules. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **Goodboy** | `akhayam99/goodboy` | `MIT` | TypeScript | Gives each agent a worktree and carries forward prior goals and decisions. | `awesome-agent-orchestrators.md`, `topic-ade.json`, `topic-git-worktree-agent.json` |
| **Helicon** | `harjjotsinghh/helicon` | `MIT` | TypeScript | Aggregates project threads with inline diffs, approvals, cost, and IDE plugin. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-ai-coding-agent.json` |
| **Yardlet** | `zzunkie/yardlet` | `MIT` | Swift / macOS | Keeps real CLI logins, multi-account limits, handoffs, and shared MCP mode. | `awesome-agent-orchestrators.md`, `topic-ade.json`, `topic-git-worktree-agent.json` |
| **Komla** | `kobbe-dev/komla` | `MIT` | TypeScript | Runs local or SSH agents in separate worktrees with clear wait states. | `awesome-cli-coding-agents.md`, `topic-agent-orchestrator.json`, `topic-git-worktree-agent.json` |
| **agentglass** | `sirallap/agentglass` | Unstated | Desktop | Reboot-safe terminals, built-in browser, session cost, and risky-action hold. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **AionUi** | `iofficeai/aionui` | Unstated | Desktop / Web | Runs multiple CLIs with MCP, ACP, file previews, schedules, and WebUI access. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Caprock** | `dspv/caprock` | Unstated | Desktop / Mobile | Local tracker shows wait states, API-equivalent cost, and plan limit headroom. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **jean** | `coollabsio/jean` | Unstated | Desktop / Web | Coordinates Claude, Codex, and OpenCode across projects and Git worktrees. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `awesome-cli-coding-agents.md` |
| **supacode** | `supabitapp/supacode` | Unstated | macOS | Native macOS control center dedicated to worktree-per-agent sessions. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `awesome-cli-coding-agents.md` |
| **iCode Workbench** | `icodehq/icode-workbench` | `Apache-2.0` | TypeScript | Durable task queue tracks retries and separates review sign-off from exit code. | `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **lanes** | `lanes-sh/app` | Unstated | ADE | Places issues, worktrees, agent sessions, and loops onto one lane board. | `topic-ade.json`, `topic-agentic-coding.json` |
| **Octopus** | `aidotnet/octopus` | `MIT` | C# / .NET / Avalonia | ACP GUI supports 61 agents, worktrees, sandboxes, SSH, and encrypted mobile. | `topic-ade.json`, `topic-ai-coding-agent.json`, `topic-git-worktree-agent.json` |
| **OpenCognit** | `opencognit/opencognit` | `NOASSERTION` | Desktop | Local zero-telemetry window runs five agent CLIs side by side with checks. | `topic-ade.json` |
| **wicked-studio** | `mikeparcewski/wicked-studio` | `MIT` | TypeScript | Chat-driven ADE starts jobs, collects evidence answers, and builds dashboards. | `topic-ade.json` |
| **pidone** | `pphboy/pidone` | `Apache-2.0` | TypeScript | Local-first ADE adds spec-driven flows and per-role model selection. | `topic-ade.json` |
| **Moontors** | `moontors/moontors` | Unstated | Desktop | Cross-platform ADE hub for four CLI coding agents; sparse repo metadata. | `topic-ade.json` |
| **aka** | `kellastico/aka` | `Apache-2.0` | TypeScript | Local-first, task-driven desktop ADE decoupled from specific vendors. | `topic-ade.json` |
| **onixlabs-studio** | `onix-labs/onixlabs-studio` | `MIT` | TypeScript | Cross-platform desktop ADE shell with multi-agent workflow layout. | `topic-ade.json` |
| **Zero** | `egor-baranov/zero` | Unstated | TypeScript | Desktop ADE wrapper for frontier coding agents. | `topic-ade.json` |
| **teamree** | `zero-abd/teamree` | `MIT` | TypeScript | Team-focused ADE aimed at parallel multi-developer agent runs. | `topic-ade.json` |
| **maverick** | `justmalhar/maverick` | Unstated | TypeScript | Keyboard-first local layer runs multiple CLI agents in Git worktrees. | `topic-ade.json` |
| **moly** | `molylab/moly` | `Apache-2.0` | TypeScript | Minimal ADE follows a goal, plan approval, and cross-project progress loop. | `topic-ade.json` |
| **octant** | `ogard-labs/octant` | `MIT` | TypeScript | Local-first macOS workspace for chat, work, and code across user servers. | `topic-ade.json` |
| **velion** | `velion-spa/velion` | Unstated | macOS / iOS | Closed-beta Mac and iPhone app groups four agent harnesses into one inbox. | `topic-ade.json` |
| **operad** | `operad-io/operad` | `MIT` | TypeScript | Desktop app, Telegram bot, and open kernel drive plan-verify-merge flows. | `topic-ade.json` |
| **consort-ade** | `mitchmeyer1/consort-ade` | `MIT` | TypeScript | Ties every task to a worktree, PR review, notes, and terminal in one app. | `topic-ade.json` |
| **tutti** | `tutti-os/tutti` | `Apache-2.0` | TypeScript | Collaborative workspace designed for people and agents to build together. | `topic-coding-agent.json` |
| **Open Cowork** | `opencoworkai/open-cowork` | `MIT` | TypeScript | Desktop installer for Claude Code, MCP, skills, sandbox, and chat bridges. | `topic-coding-agent.json` |
| **AgentWorks** | `manishiitg/agentworks` | Unstated | Desktop / Server | Runs per-agent OS sandboxes with watchers, shared browser, Slack, and Gmail. | `awesome-agent-orchestrators.md` |
| **Cloudroom** | `davidondrej/cloudroom` | Unstated | Desktop / Cloud | Teleports live sandboxed agent threads between Mac and self-hosted cloud. | `awesome-agent-orchestrators.md` |
| **Ignite** | `ker0olos/ignite` | Unstated | Desktop / `pi` | Runs worktree chats with OS-sandboxed bash and screenshot annotation tools. | `awesome-agent-orchestrators.md` |
| **kun** | `kunagent/kun` | `NOASSERTION` | TypeScript | Local-first workspace shares one runtime across desktop GUI and TUI modes. | `topic-ai-design.json`, `topic-coding-agent.json` |
| **cerium** | `ceriumhq/cerium` | `Apache-2.0` | TypeScript | Combines seven agents in one thread with cross-lab review and failover. | `topic-ade.json`, `topic-agent-orchestrator.json` |
| **kite** | `lumenlanai/kite` | `Apache-2.0` | Go / Web | Self-hosted browser ADE dispatches agents across machines with task handoff. | `topic-ade.json` |
| **mux** | `coder/mux` | Unstated | Desktop | Coder desktop workspace runs multiple agents in parallel Git worktrees. | `awesome-ade.md`, `awesome-cli-coding-agents.md` |
| **sozoro** | `k9i-0/sozoro` | `MIT` | Dart | Mobile-first self-hosted ADE for iPhone, Android, iPad, and Mac clients. | `topic-ade.json`, `topic-coding-agent.json` |
| **takopi** | `banteg/takopi` | Unstated | Chat Bridge | Telegram bridge maps four coding agent sessions into chat threads. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **ClaudeClaw** | `sbusso/claudeclaw` | Unstated | Plugin | Routes Slack, WhatsApp, and Telegram into OS-sandboxed agent sessions. | `awesome-ade.md` |
| **Afar** | `nk-batman21/afar` | Unstated | Plugin / Web | End-to-end encrypted phone and browser bridge with zero user accounts. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **IM.codes** | `im4codes/imcodes` | Unstated | Mobile / Web | Remote control layer adds terminal, Git view, localhost preview, and schedules. | `awesome-agent-orchestrators.md` |
| **hare** | `tigerdwgth/hare` | `MIT` | JavaScript | Aggregates sessions across dev hosts with mobile and Feishu status alerts. | `topic-ade.json` |
| **pwragent** | `pwrdrvr/pwragent` | `MIT` | TypeScript | Connects four CLIs to six chat apps with schedules and token limits. | `topic-ade.json` |
| **cc-haha** | `nanmicoder/cc-haha` | `NOASSERTION` | TypeScript | Local desktop workbench with worktrees, diffs, skills, computer use, and chat. | `topic-coding-agent.json` |
| **dsha** | `dsh-app/dsha` | `MIT` | Java / Android | Runs DeepSeek Harness inside rootless Ubuntu on Android with ADB link. | `topic-coding-agent.json` |
| **aizen** | `talmetis-labs/aizen` | `Apache-2.0` | Rust | Hosts a coding agent on PC or VPS controlled remotely from a phone. | `topic-ai-coding-agent.json` |
| **zoes** | `mingo023/zoes` | `MIT` | Rust | Mission control hub for CLI coding agents on macOS, Linux, and iPhone. | `topic-git-worktree-agent.json` |
| **Perch** | `asafofer/perch` | Unstated | macOS Notch | Notch app gives one-key approve or deny and jumps straight to target panes. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Codealong** | `codealong/codealong` | Unstated | Desktop | Tracks active local sessions by repo, worktree, branch, PR, and plan limits. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **MultiCC** | `lsjwzh/MultiCC` | Unstated | Self-hosted | Keeps one task and worktree intact while switching between different agents. | `awesome-agent-orchestrators.md` |
| **Moonfold** | `mr-dark-debug/moonfold` | Unstated | Desktop / Web | QR-pairs Android phones and hands tasks off on agent usage-limit hits. | `awesome-agent-orchestrators.md` |
| **Friday** | `splashxmoon/friday` | Unstated | Desktop | Shares a task board, agent chat, diffs, and limit handoff across worktrees. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **ai-maestro** | `23blocks-OS/ai-maestro` | `MIT` | TypeScript | Dashboard spanning multiple machines, adding memory search, code-graph queries, and agent-to-agent messaging. Claude, Aider, Cursor. | `awesome-agent-orchestrators.md` (875 stars) |
| **agent-squid** | `agent-squid/squid` | `MIT` | Python | Browser UI organized into named lanes (`#topic@agent`), with context shared across agents and a realtime quota gauge. | `awesome-agent-orchestrators.md` (20 stars) |
| **AI4Kanban** | `wildcrane-ai/wildcrane` | `Apache-2.0` | TypeScript | AI project manager that turns rough ideas into actionable tasks, coordinates coding agents through planning and implementation, and builds shared... | `awesome-agent-orchestrators.md` (52 stars) |
| **Agetor** | `alamops/agetor` | `MIT` | TypeScript | The harness orchestrator: local-first kanban for running Claude Code, Codex, and other CLI coding agents in parallel, each in its own git worktree. MIT. | `awesome-agent-orchestrators.md` (147 stars) |
| **Althar** | `AltharIDE/althar` | `Apache-2.0` | TypeScript | Desktop ADE that assigns coding tasks to agents such as Claude Code, Codex, and OpenCode and hands their changes to a separate model for review. | `awesome-agent-orchestrators.md` (59 stars) |
| **clave** | `antasphere/clave` | `MIT` | TypeScript | Native macOS app with split and grid layouts, session groups, SSH remote sessions, and usage analytics for Claude Code. | `awesome-agent-orchestrators.md` (55 stars) |
| **SpecWithCode** | `anton-abyzov/persi` | `MIT` | TypeScript | Desktop app for macOS, Windows and Linux where a coordinator splits a goal into worker threads in their own git worktrees across your paired machines... | `awesome-agent-orchestrators.md` (31 stars) |
| **Harness by Autonomous** | `autonomous-ai/openharness` | `MIT` | TypeScript | Open-source desktop and mobile command center for supervising Claude Code, Codex, OpenCode, and other coding agents across machines. | `awesome-agent-orchestrators.md` (1,602 stars) |
| **omg.dev** | `BennyKok/omg.dev` | `MIT` | TypeScript | Open-source parallel-agent harness: run coding agents on your own computer or a hosted one, controlled from a single web UI with a mobile client... | `awesome-agent-orchestrators.md` (562 stars) |
| **kira** | `checkfu/kira` | `MIT` | TypeScript | Open-source workspace for small teams optimizing for agents: own your context, self-hosted on Cloudflare. | `awesome-agent-orchestrators.md` (32 stars) |
| **Clayrune** | `clayrune-io/clayrune` | `MIT` | Python | Local dashboard that runs coding agents across many projects from one board, flags the ones waiting on you, and adds schedules, unattended runs... | `awesome-agent-orchestrators.md` (23 stars) |
| **Solenta** | `currentbits/solenta` | `MIT` | JavaScript | Desktop app where every thread shares one local memory and the plan is your GitHub issues, with worktrees, Git review in the loop, and verify-gated... | `awesome-agent-orchestrators.md` (20 stars) |
| **OpenComputer** | `diggerhq/opencomputer` | `Apache-2.0` | TypeScript | Open-source, faster Devin alternative: a coding agent your team works with in Slack, running on its own computers in your cloud or theirs. | `awesome-agent-orchestrators.md` (2,115 stars) |
| **Kander** | `dualface/kander` | `MIT` | Go | Kanban board for coordinating multiple AI coding agents, with isolated git worktrees and independent reviewer agents. MIT. | `awesome-agent-orchestrators.md` (354 stars) |
| **synara** | `Emanuele-web04/synara` | `MIT` | TypeScript | GUI desktop workspace for running and managing agents across local projects. | `awesome-agent-orchestrators.md` (2,464 stars) |
| **Chief of Staff** | `evanl666/chiefofstaff` | `MIT` | Python | Local web app where a Router splits a request into workers in separate Git worktrees, follows their PRs, CI, and reviews to done, and brings back only... | `awesome-agent-orchestrators.md` (127 stars) |
| **Termexo** | `gemron/Termexo` | `MIT` | TypeScript | Runs Claude Code, Codex, and OpenCode side by side in local terminals. A connected agent can send a prompt to another terminal and read its reply... | `awesome-agent-orchestrators.md` (130 stars) |
| **Gerdr** | `gerdr-dev/gerdr` | `MIT` | Go | Desktop, browser and phone GUI that runs coding agents in splits and tabs, lets agents start and wait on other sessions, and has panels that route... | `awesome-agent-orchestrators.md` (12 stars) |
| **bb** | `get-bb/bb` | `MIT` | TypeScript | Self-controlling agentic IDE that orchestrates multiple coding agents in live threads you can follow, steer, or hand off, driven from a desktop app... | `awesome-agent-orchestrators.md` (6,912 stars) |
| **Craig** | `hallsamuel90/craig` | `MIT` | TypeScript | Keyboard-driven TUI for running Claude Code, Codex, and Cursor in isolated Git worktrees, with diffs, pull requests, and checks. | `awesome-agent-orchestrators.md` (8 stars) |
| **PtahCode** | `Hive-Academy/PtahCode` | `MIT` | TypeScript | Electron desktop app with a session rail per workspace that runs the coding CLIs already on your machine as background lanes, picks a lane per task... | `awesome-agent-orchestrators.md` (37 stars) |
| **Hub by Icons8** | `icons8/hub` | `Apache-2.0` | Python | Self-hosted dispatcher that starts, tracks and restarts Claude Code and Codex sessions from a web page or Telegram. Short-lived executors each do one... | `awesome-agent-orchestrators.md` (122 stars) |
| **Intent** | `intent-hq/intent` | `Apache-2.0` | Python | Desktop app for coordinating coding agents at scale: workspaces, notes, tasks, git, and terminals in one place, backed by a Rust daemon, with an iOS... | `awesome-agent-orchestrators.md` (522 stars) |
| **UpComputer** | `krl-gr/upcomputer` | `MIT` | TypeScript | Desktop, web, and PWA app for task-based self-orchestration: task tags and statuses trigger agents that run on a schedule or from a webhook, in... | `awesome-agent-orchestrators.md` (381 stars) |
| **Volt** | `LeulAria/volt` | `MIT` | TypeScript | Open-source agentic workspace on the VS Code core that runs agent chats side by side, each optionally in its own Git worktree, with subagents... | `awesome-agent-orchestrators.md` (44 stars) |
| **Podium ADE** | `madeinorbit/podium` | `Apache-2.0` | TypeScript | Open-source workspace for taking ideas from conversation to coordinated work with coding agents. A shared task system lets them organize the effort... | `awesome-agent-orchestrators.md` (59 stars) |
| **Olympus Coder** | `martianacademy/olympus-coder` | `Apache-2.0` | TypeScript | Desktop app and headless server for running Claude Code, Codex, Antigravity, OpenCode, and other ACP agents with parallel sub-sessions in git... | `awesome-agent-orchestrators.md` (19 stars) |
| **Threadbear** | `mikecann/threadbear` | `MIT` | TypeScript | Desktop app (Mac, Windows, Linux) for running your Claude Code, Codex, Grok, Cursor, OpenCode, and Gemini threads on the subscriptions you already... | `awesome-agent-orchestrators.md` (247 stars) |
| **alas** | `mrmans0n/alas` | `MIT` | Swift | Native macOS workspace for the whole agent loop: libghostty terminals or native chat panes across every worktree, on your Mac or over SSH, with... | `awesome-agent-orchestrators.md` (29 stars) |
| **DockTerm** | `munvard/dockterm` | `MIT` | TypeScript | Cross-platform terminal workspace that runs the real Claude Code in one pane per project, with a live sub-agent view, diff review, Git, and permission... | `awesome-agent-orchestrators.md` (53 stars) |
| **Lookout for VS Code** | `nimrod-teich/lookout` | `MIT` | TypeScript | VS Code extension that puts every agent session on one board in the side bar, quotes what a waiting session asks (the command, file or question), jumps... | `awesome-agent-orchestrators.md` (6 stars) |
| **Nuphos** | `nuphos/nuphos` | `Apache-2.0` | TypeScript | Desktop and web workspace where a team runs Claude Code and Codex via ACP adapters across people and machines, with sessions that outlive any single... | `awesome-agent-orchestrators.md` (1,081 stars) |
| **SpaceApp** | `oll4com/spaceapp` | `MIT` | TypeScript | Self-hosted web workspace that runs coding CLIs side by side as terminal panes in persistent rooms, reachable from a computer or phone, with managed... | `awesome-agent-orchestrators.md` (27 stars) |
| **Cezar** | `open-mercato/cezar` | `MIT` | TypeScript | Open-source orchestrator and ADE for running Claude Code, Codex, OpenCode, Pi, and other coding agents in parallel — locally or 24/7 on your own server. | `awesome-agent-orchestrators.md` (1,280 stars) |
| **Poracode** | `Porabuild/Poracode` | `Apache-2.0` | TypeScript | One window for all your AI coding agents: run Claude, Codex, OpenCode, Gemini, Antigravity, Cursor, and Copilot side-by-side with terminal and chat in... | `awesome-agent-orchestrators.md` (127 stars) |
| **pitwall** | `quanticstudios/pitwall` | `MIT` | Go | Desktop terminal for parallel coding agents with workers in separate Git worktrees, a live status sidebar, an inbox for waiting agents, and diff... | `awesome-agent-orchestrators.md` (24 stars) |
| **vibecraft** | `rayzhudev/vibecraft` | `Apache-2.0` | TypeScript | RTS-style workspace for commanding coding agents. | `awesome-agent-orchestrators.md` (35 stars) |
| **Fennec** | `runta-dev/fennec` | `Apache-2.0` | Go | Always-on home for your agents: run Codex, Claude Code, and Antigravity on a cloud computer that stays on, let spare Macs and Linux machines take the... | `awesome-agent-orchestrators.md` (40 stars) |
| **clideck** | `rustykuntz/clideck` | `MIT` | JavaScript | Chat-app-style dashboard with autopilot routing between agents and full control from a phone. Claude Code, Codex, Gemini CLI, OpenCode. | `awesome-agent-orchestrators.md` (161 stars) |
| **agent-feed** | `ryanlanciaux/agent-feed` | `MIT` | TypeScript | Self-hosted X-style feed for steering coding agents: post `@coder fix the login bug` and the tagged agent gets the work, an untagged post goes to a... | `awesome-agent-orchestrators.md` (8 stars) |
| **Opensky** | `saadkamal/opensky` | `MIT` | JavaScript | Free AI desktop agent for macOS, Windows, and Linux: control your desktop by voice or text — open apps, click, scroll, and type across windows — with... | `awesome-agent-orchestrators.md` (6,321 stars) |
| **GraphCode** | `scgopi/GraphCode` | `MIT (kit/cli)` | Swift | macOS app that wires agent sessions into a graph: each node is a live terminal you can attach to mid-run, each edge a hand-off, message, or spawn that... | `awesome-agent-orchestrators.md` (170 stars) |
| **octomux** | `ShreyPaharia/octomux` | `MIT` | TypeScript | Local dashboard with a kanban fleet view, one unified permission inbox across agents, and in-app diff review. | `awesome-agent-orchestrators.md` (27 stars) |
| **Taskdesk** | `dreamshiftdev/dreamshift` | `MIT` | TypeScript | Self-hosted inbox that runs each task as a background agent session on your server or Mac; an orchestrator answers routine stops and sends only real... | `awesome-agent-orchestrators.md` (239 stars) |
| **Threadlines** | `Threadlines/threadlines` | `MIT` | TypeScript | Desktop app where each thread can run in its own Git worktree beside a live browser, terminal, and source control, and a second agent can join a thread... | `awesome-agent-orchestrators.md` (67 stars) |
| **Claudette** | `utensils/claudette` | `MIT` | Rust | Companion app for Claude Code that runs parallel agents in isolated git worktrees, with plan approvals, checkpoints, workspace forking, and a CLI a... | `awesome-agent-orchestrators.md` (96 stars) |
| **Freefall** | `walidboulanouar/freefall` | `MIT` | Python | Voice + screen agent for macOS that works with any model: talk, it clicks — it sees your screen and drives real apps for you. | `awesome-agent-orchestrators.md` (34,555 stars) |
| **taskpods** | `yanairon/taskpods` | `MIT` | Python | Lightweight, agent-agnostic CLI that runs parallel coding-agent tasks in isolated Git worktrees and branches, with list, PR, cleanup, and abort... | `awesome-agent-orchestrators.md` (5 stars) |
| **Melon** | `ybouane/melon` | `Apache-2.0` | TypeScript | Chromium browser built around project Spaces: each project keeps its tabs, terminal, editor, git, and Claude or Codex agents together, opened in the... | `awesome-agent-orchestrators.md` (123 stars) |
| **qm** | `yc-software/qm` | `MIT` | TypeScript | Multiplayer harness where each teammate gets an isolated workspace to run agents independently, driven from Slack or the web. | `awesome-agent-orchestrators.md` (16,686 stars) |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Desktop worktree hubs (`Arbor`, `CodexMonitor`, `jean`, `bb`)** | Bound one linked Git worktree per agent session with terminals and diffs (`bb` `6,912` stars; `penso/arbor` `ARCHIVED` at `20260316.01`, `842` stars). | Established worktree-per-agent as the dominant ADE pattern. |
| **Mobile & chat bridges (`Superagent`, `wmux`, `Afar`, `Octopus`)** | Added iOS/Android companions, notch approvals (`Perch`), and Telegram/Slack relays. | Proved demand for away-from-desk supervision and approvals. |
| **Voice, screen & multiplayer (`Freefall`, `Opensky`, `qm`)** | Scaled community interest (`Freefall` `34,555` stars, `qm` `16,686` stars) in voice and multiplayer workspaces. | Expanded ADE expectations beyond solo terminal tabs. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Subsystem | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| Worktree base dir & cleanup hooks | App-local | Creates linked Git worktrees per session; rarely uses CoW reflinks. |
| Multi-account OAuth caches | User-local | Switches personal/work CLI credentials (`Yardlet`, `MultiCC`); often unencrypted. |
| Chat/mobile relay tokens | Bot / Web | Connects `Telegram`, `Discord`, `Slack`, or QR web relays (`takopi`, `IM.codes`). |
| **Unified config schema** | Cluster-wide | All `107` repositories define separate settings and keymaps. |

---

## Developer Workflow Analysis

1. **Create worktree session:** Developer launches a task in a linked Git worktree with embedded terminal and diff view.
2. **Switch accounts on rate limit:** Operator swaps credentials (`Yardlet`, `Moonfold`, `Friday`) when hitting quota caps.
3. **Approve from phone/chat:** Companion app or bot relays permission prompts and diffs away from the workstation.
4. **Launch local services:** Helper (`lpm`) boots dev servers or previews alongside active worktrees.
5. **Merge manually via PR:** Human inspects diffs and resolves conflicts because most hubs omit `Refinery` merge queues.

---

## Empirical Metrics and Benchmarks

* **Cluster scale:** `107` tracked repositories confirm worktree-per-agent isolation as the dominant desktop ADE paradigm.
* **Worktree disk and RAM bloat:** Standard non-CoW Git checkouts duplicate `target/` and `node_modules/` directories rapidly (`Unmeasured` exact delta vs. `srx-vcs` CoW reflinks).
* **Electron vs. native RSS:** Chromium-backed hubs consume much more idle memory than `srxd` (`<50 MB` target; `Unmeasured` across all 107 entries).

---

## Security Posture, CVEs, and User Pain Points

* **Third-party chat relay exposure:** Routing terminal approvals and diffs through Telegram/Discord/Slack bots leaks private source snippets to external chat servers.
* **Plaintext account caches:** Multi-account hub switchers frequently store OAuth tokens unencrypted on disk without OS keyring sealing.
* **Missing OS sandboxing:** Almost all desktop wrappers run child CLI agents with full host user privileges.
* **Unverified SPDX metadata:** Numerous entries omit explicit licenses or use `NOASSERTION`, barring source copying into `MIT` Sharbh.

---

## Architectural Trade-offs and Limitations

* **Heavy TypeScript runtime overhead:** Over half of this cluster ships Electron or Node desktop wrappers that inflate idle RSS past several hundred megabytes.
* **Duplicated remote relay stacks:** Many entries build bespoke mobile bridges (`Telegram`, `Feishu`, `QR relays`) with uneven end-to-end encryption models.
* **Shallow worktree isolation:** Standard `git worktree` checkouts share disk copies slowly on large repos and omit OS sandbox confinement.
* **No full editor or verification core:** Diff panels let users read patches without integrated `ropey` editing, blind holdout tests, or `ChangeId` stacks.
* **License gaps:** Twenty-two earlier harvest entries omit explicit SPDX licenses and three carry `NOASSERTION`; all 50 added tail entries carry verified permissive SPDX.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | One-key notch approvals (`Perch`), limit handoffs (`Moonfold`, `Friday`, `Yardlet`), E2EE zero-account bridges (`Afar`, `Octopus`), and huge community momentum (`107` repos). |
| **Weaknesses** | Electron/Node RAM bloat across over half the cluster; non-CoW disk duplication; third-party chat relays leaking diffs; plaintext OAuth caches; missing OS sandboxes; `25` entries with license gaps. |
| **Opportunities** | Combining instant CoW worktrees, zero-SaaS `iroh` P2P mobile approvals, and `Cedar` policies fulfills all 107 repos' UX goals in one daemon. |
| **Threats** | Native pure-Rust `srx-ui` + `srx-vcs` + `srx-relay` supersedes fragmented Electron hubs on RAM, privacy, and security. |

### Strategic Takeaways

* Pair instant `APFS clonefile`/`FICLONE` CoW worktrees (`srx-vcs`) with `iroh` E2EE QR pairing across Web, Mobile, Tablet, and TV.
* Replace third-party Telegram/Slack diff relays and plaintext account switchers with OS-keyring custody and `Cedar` holds.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Worktree ADE cluster (`107` repos)** | `MIT`, `Apache-2.0`, `NOASSERTION`, unstated | >50% Electron/Node (`Unmeasured` RSS); non-CoW disk bloat | Zero license fee; high RAM/disk & chat-relay leak cost |
| **Single-vendor desktop ADEs** | Proprietary SaaS/desktop | Vendor cloud relays & account locks | Monthly seat fees & vendor lock-in |
| **Sharbh (`srx-vcs` + `srx-ui` + `srx-relay`)** | Pure-Rust **`MIT`** 6-surface ADE | `<50 MB` `srxd` + CoW reflinks; full `Airgap-Local` + `iroh` | Zero license cost; zero SaaS relay dependency |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Multi-worktree developer** | Run parallel agent branches cleanly without clobbering files or ports. | Low switching cost: switch linked Git checkouts to `srx-vcs` CoW worktrees. |
| **Mobile-supervising builder** | Approve blocked prompts and inspect diffs from phone or notch fast. | Strong pull off Telegram/Slack bots to E2EE `iroh` QR pairing. |
| **Security / enterprise lead** | Keep private diffs and OAuth tokens off third-party chat servers. | High churn off chat relays and plaintext caches to OS keyring + `Cedar`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Worktree ADE Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Third-party chat relays lack per-device hardware revocation. | Authenticate paired devices via `iroh` Ed25519 + `Srx::Peer`. |
| **Tampering** | Raw agent exit codes get confused with passing verification. | Separate exit codes from `srx-oracle` signed receipts (`iCode Workbench` lesson). |
| **Repudiation** | Ad-hoc hub approvals leave zero signed `ChangeId` records. | Log approvals, diffs, and verdicts inside `srx-audit.db`. |
| **Information Disclosure** | Telegram/Discord/Slack bots transmit diffs; plaintext OAuth caches leak. | Eliminate chat SaaS relays; seal tokens inside OS keyring. |
| **Denial of Service** | Electron hubs + non-CoW `target/` copies exhaust RAM and disk. | Use native `srx-ui` + CoW reflinks + Resource Lease Broker. |
| **Elevation of Privilege** | Desktop wrappers spawn child CLIs with full host user privileges. | Confine every worktree inside `srx-sandbox` + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Chat bot leaks private diff externally** | Critical | High | Egress audit | Use direct `iroh` E2EE relay; zero Telegram/Slack diff posting. |
| **Plaintext OAuth token cache stolen** | Critical | Medium | Storage scan | Seal all tokens inside OS keyring + host egress proxy. |
| **Non-CoW worktrees fill laptop SSD** | Medium | High | Disk monitor | Use `APFS clonefile` / Linux `FICLONE` reflinks in `srx-vcs`. |
| **Unverified-license dependency enters core** | Critical | Low | `cargo-deny` / audit | Study cluster concepts clean-room; compile allowlisted `MIT` only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-agent developers, mobile-supervising builders, and engineering teams running parallel Claude Code, Codex, and OpenCode sessions in linked Git worktrees. |
| **Positioning & Messaging** | Positions `107` repos (`bb` `6,912` stars, `openharness` `1,602` stars, `arbor` `842` stars archived, `Freefall` `34,555` stars) as worktree cockpits, notch approvers, and chat bridges. |
| **Distribution & Acquisition Channels** | Distributes via GitHub releases, macOS/Windows/Linux desktop installers, PWA/web apps, iOS/Android companions, and Telegram, Discord, Slack, or Feishu bot relays. |
| **Pricing, Packaging & Monetization** | Mostly free OSS (`MIT`, `Apache-2.0`, `NOASSERTION`, plus `22` earlier harvest entries omitting SPDX) wrapping paid `BYOK` CLI subscriptions (`Undisclosed` commercial plans on closed-beta tools). |
| **Sales Motion & Adoption Loop** | Lands via one-click worktree-per-agent visibility, usage-limit handoffs (`Moonfold`, `Friday`, `Yardlet`), and phone QR pairing, then locks into custom desktop layouts and chat bots. |
| **Ecosystem, Partnerships & Moats** | Differentiates through multi-CLI orchestration (`Claude`, `Codex`, `OpenCode`), `ACP` wrappers (`Octopus` 61 agents), notch alerts (`Perch`), and local service runners (`lpm`). |
| **Retention, Expansion & Risks** | Risks include Electron/Node RAM bloat across >50% of repos, non-CoW `target/` copies, Telegram/Slack leaks, plaintext OAuth caches, zero OS sandboxes, and `25` license-gap entries. |

### Sharbh Counter-GTM Playbook

* Displace fragmented hubs when teams hit SSD bloat from non-CoW `target/` copies or Electron multi-window RAM ceilings. Target compliance blocks on Telegram/Slack diff relays and plaintext OAuth caches.
* Migrate parallel worktrees onto `srx-vcs` `APFS clonefile`/`FICLONE` CoW snapshots tied to `jj` `ChangeId` (`FF-VCS-001`, `ADR-0003`) and `iroh` E2EE QR pairing (`srx-relay`, `ADR-0001`, `ADR-0006`). Run `<50 MB` `srxd` + `<15 MB` `srx-pty` (`ADR-0005`) with `srx-oracle` + `Refinery` sign-off (`ADR-0002`, `ADR-0008`).
* Deliver every high-value pattern (notch/mobile holds, limit failover, service launches) in one pure `MIT` Rust daemon backed by `Cedar` + `srx-sandbox` confinement and OS-keyring custody (`ADR-0004`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* One-key notch approvals (`Perch`), usage-limit handoffs (`Moonfold`, `Friday`, `Yardlet`), and task continuity (`MultiCC`) eliminate real daily friction.
* Encrypted zero-account remote bridges (`Afar`, `Octopus`) prove safe mobile control without mandatory SaaS logins.
* Local service launchers (`lpm`), screenshot markup (`Ignite`), and cost headroom bars (`Caprock`) refine operator ergonomics.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Instant CoW worktrees:** Uses `APFS clonefile` and Linux `FICLONE` snapshots tied to `jj` `ChangeId` revisions inside `srx-vcs` (`ADR-0003`, `FF-VCS-001`).
* **Built-in `iroh` P2P remote control:** Replaces fragile Telegram relays with end-to-end encrypted QR pairing across Web, Mobile, Tablet, and TV (`ADR-0001`, `ADR-0006`).
* **Zero Electron bloat:** Delivers native `MIT` Rust UI backed by `<15 MB` base RSS `srxd` and crash-isolated `srx-pty` sessions (`ADR-0005`).
* **Native policy and limit failover:** Enforces `Cedar` holds on risky calls and swaps providers smoothly while preserving worktree state (`ADR-0004`, `ADR-0007`).
* **Integrated verification gate:** Separates agent exit codes from human and `srx-oracle` sign-off (`iCode Workbench` lesson) with signed receipts (`ADR-0002`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron-heavy desktop shells duplicating browser engines per window.
* Third-party chat SaaS relays required to approve local code changes from a phone.
* Unsandboxed worktree checkouts that leave user dotfiles and SSH keys exposed.
* Fragile multi-account scraping or unverified `NOASSERTION` runtime dependencies.

---

## Primary Sources

* [penso/arbor](https://github.com/penso/arbor)
* [dimillian/codexmonitor](https://github.com/dimillian/codexmonitor)
* [pungme/superagent-desktop](https://github.com/pungme/superagent-desktop)
* [openwong2kim/wmux](https://github.com/openwong2kim/wmux)
* [sahithvibudhi/vibe-tree](https://github.com/sahithvibudhi/vibe-tree)

---

## Cross-References

* [Conductor Dossier](../conductor/README.md)
* [Superset and Paradev Dossier](../superset-paradev/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Orca Dossier](../orca/README.md)
* [GitButler Dossier](../gitbutler/README.md)
* [Collaboration Specification](../../specs/collab.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
