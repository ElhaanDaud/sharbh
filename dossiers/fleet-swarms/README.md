# Multi-Agent Fleet Swarms and Loop Orchestrators

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 114 fleet orchestrators, multi-agent swarm coordinators, autonomous loop runners, and ticket-to-PR engines
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, Go, TypeScript, and Python orchestrators over worktrees, `tmux`, containers, MCP, and ACP
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [orkas-ai/orkas](https://github.com/orkas-ai/orkas) | [andymik90/aperant](https://github.com/andymik90/aperant) | [automaker-org/automaker](https://github.com/automaker-org/automaker) | [charlie85270/dorothy](https://github.com/charlie85270/dorothy)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Orkas-AI/Orkas` | SPDX `MIT` | release `v2026.12.11` | stars `6,458` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Strong | Most swarm coordinators, loop runners, and ticket dispatchers expose CLI drivers. |
| **TUI** | Partial | `ralph-tui`, `ccswarm`, `neosh`, `contrabass`, and `yylo` offer terminal boards. |
| **Desktop GUI** | Partial | `orkas`, `aperant`, `automaker`, `dorothy`, `wsp`, and `ralph-desktop` ship GUIs. |
| **IDE** | None | Entries orchestrate external CLIs instead of native code editors. |
| **Web** | Partial | Self-hosted web boards (`delegatus`, `yao`, `paperclip`, `open-swe`) monitor fleets. |
| **Mobile** | Minimal | `yao` and `delegatus` expose responsive web or chat bridges for remote review. |
| **Tablet** | None | No entry provides a dedicated tablet split layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Worktree + `tmux` fan-out:** Majority of entries automate `git worktree add` paired with detached `tmux` panes running Claude Code, Codex, Gemini CLI, or OpenCode concurrently.
* **Ticket-to-PR loops:** Autonomous runners watch GitHub Issues, Linear, or Jira queues, spawn worker loops, retry failing tests, and push draft PRs.
* **External protocol adapters:** Emerging swarm layers expose MCP servers or ACP bridges so a supervisor agent spawns, reads, steers, and stops sibling workers.
* **Scale without governance:** Few entries enforce single-lease claiming, circuit breakers, or sequential merge queues across >5 concurrent workers.

---

## Core Concepts and Technical Mechanisms

This cluster groups 114 swarm coordinators, autonomous retry loops, and ticket-to-PR runners. Every entry informs Sharbh's native `srx-orchestrate` DAG scheduler, Refinery merge queue, and `srx-oracle` verification loop.

```mermaid
flowchart LR
    Tickets["Issues / Kanban / Task Queue"] --> Coord["Fleet Swarm Coordinator (114 Tools)"]
    Coord --> W1["Worker 1 (Worktree + tmux)"]
    Coord --> W2["Worker 2 (Worktree + Container)"]
    Coord --> W3["Worker N (ACP / MCP Subprocess)"]
    W1 --> Retry["Autonomous Retry / Test Loop"]
    W2 --> Retry
    W3 --> Retry
    Retry --> Merge["Draft PRs (No Shared Holdout Queue)"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Orkas** | `orkas-ai/orkas` | Unstated | Desktop | Commander agent splits goals across specialists with separate memory and skills. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Aperant** | `andymik90/aperant` | Unstated | Desktop | Runs up to 12 agent terminals with QA loops and merge conflict resolution. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **automaker** | `automaker-org/automaker` | Unstated | Desktop | Converts Kanban cards into isolated worktree runs with tests and commits. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **dorothy** | `charlie85270/dorothy` | Unstated | Desktop | Combines agent orchestration with automations, Kanban boards, and MCP servers. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **WSP** | `wsp-labs/wsp` | Unstated | Desktop / CLI / MCP | Syncs memory, skills, MCPs, and configs across local and cloud workspaces. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **ordewell** | `ordewell/ordewell` | `Apache-2.0` | TypeScript | Turns a goal into editable task plans and checks completion evidence outputs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-agent-orchestrator.json` |
| **Delegatus** | `latand/delegatus` | `MIT` | TypeScript | Local web board drives build and fresh read-only review stages per worktree. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **ivy-tendril** | `ivy-interactive/ivy-tendril` | Unstated | Orchestrator | Drives plan-based lifecycles with verification gates and human checkpoints. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **Navide** | `navide-dev/navide` | `MIT` | Python | Orchestrates AI software teams across workflows, context, and human reviews. | `topic-ade.json` |
| **Atlas ADE** | `the-anthropocene/atlas-ade` | `MIT` | Python | Runs each card through worktree, build, separate review, and graph tests. | `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **rookery** | `cchuyong/rookery` | `Apache-2.0` | TypeScript | Coordinates memory-backed agents across worktrees, CLI, desktop, and Slack. | `topic-ade.json` |
| **brainswat-beta** | `brainswat/brainswat-beta` | `Apache-2.0` | Python | Runs three agent CLIs as one cross-host team gated by local test suites. | `topic-ade.json` |
| **Alook** | `alookai/alook` | `Apache-2.0` | TypeScript | Gives local agents persistent handles, inboxes, and shared rooms with people. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-coding-agent.json` |
| **Sno Station** | `sno-ai/sno-station` | `Apache-2.0` | TypeScript | Shares encrypted memory and a mailbox with limit-based cross-vendor handoff. | `awesome-agent-orchestrators.md`, `topic-agentic-coding.json`, `topic-ai-coding-agent.json` |
| **claude_codex_bridge** | `seemseam/claude_codex_bridge` | `NOASSERTION` | Python | Combines multiple vendor CLI agents in one visible collaboration session. | `awesome-agent-orchestrators.md`, `awesome-cli-agents.md`, `topic-coding-agent.json` |
| **ACRYL** | `acryldev/acryl` | `MIT` | TypeScript | Builds plugin-based agentic apps packaged as Blends across desktop and web. | `topic-ade.json`, `topic-agentic-coding.json` |
| **yao** | `yaoapp/yao` | `NOASSERTION` | Go | Self-hosted task board and workspace accessible from desktop, web, and phone. | `topic-coding-agent.json` |
| **ccswarm** | `nwiizo/ccswarm` | Unstated | TUI | Runs role-specialized agent teams inside separate Git worktrees. | `awesome-ade.md` |
| **neosh** | `neoswarm/neosh` | `MIT` | Rust | Lightweight TUI agent orchestrator for terminal power users. | `topic-git-worktree-agent.json` |
| **Concord MCP** | `get-concord-ai/concord-mcp` | `MIT` | TypeScript | Shared MCP protocol for work claims, collision checks, and review handoffs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-agentic-coding.json` |
| **hcom** | `aannoo/hcom` | Unstated | CLI | Lets agents message, observe, and start peer agents across terminal panes. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **buzz** | `block/buzz` | Unstated | Nostr Relay | Gives agents keys and audit trails on a self-hosted Nostr relay channel. | `awesome-agent-orchestrators.md` |
| **crewvela** | `token-hunter/crewvela` | `MIT` | Rust | Desktop multi-agent room with bot chat, templates, Feishu, and handoffs. | `topic-git-worktree-agent.json` |
| **agent-swarm** | `desplega-ai/agent-swarm` | `MIT` | TypeScript | Lead agent delegates work to container workers with schedules and gates. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |
| **ClawTeam** | `hkuds/clawteam` | Unstated | `tmux` / P2P | Agents start teammates and coordinate through file or P2P inboxes. | `awesome-agent-orchestrators.md` |
| **multi-agent-shogun** | `yohey-w/multi-agent-shogun` | Unstated | `tmux` | Three-tier hierarchy runs up to 10 agents over `tmux` without API overhead. | `awesome-agent-orchestrators.md` |
| **NXTG-Forge** | `nxtg-ai/forge-orchestrator` | Unstated | Rust | Single binary runs adversarial verify pipeline with file locks and drift checks. | `awesome-agent-orchestrators.md` |
| **paperclip** | `paperclipai/paperclip` | Unstated | Web / Server | Heartbeat platform assigns tickets to agents under budgets and org charts. | `awesome-agent-orchestrators.md` |
| **Raven** | `evermind-ai/raven` | Unstated | DAG Engine | Plans tasks as DAGs across built-in and third-party ACP or CLI agents. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **ralph-tui** | `subsy/ralph-tui` | Unstated | TUI | Drives one agent through a task list with live terminal progress views. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **ralph-orchestrator** | `mikeyobrien/ralph-orchestrator` | Unstated | Loop Runner | Role-based loop runner repeats tasks until exit criteria pass. | `awesome-agent-orchestrators.md`, `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **ralphex** | `umputun/ralphex` | Unstated | Loop Runner | Runs each plan step in a fresh session with retries, review, and commits. | `awesome-agent-orchestrators.md` |
| **LoopTroop** | `looptroop-ai/looptroop` | Unstated | Web / Worktree | Uses a model council to plan and fresh-context loops to retry failed units. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **YYLO** | `yylo-dev/yylo` | Unstated | CLI / TUI | Enforces typed task boundaries and a risk-based merge queue with receipts. | `awesome-agent-orchestrators.md` |
| **MartinLoop** | `keesan12/martin-loop` | Unstated | Loop Runner | Caps spend, enforces policy, verifies output, rolls back errors, saves receipts. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **nightshift** | `orwa-mahmoud/nightshift` | `MIT` | Rust | Runs autonomous shifts with recovery and per-item evidence receipts. | `topic-agentic-coding.json` |
| **Ralph Desktop** | `liuxiaopai-ai/ralph-desktop` | Unstated | Rust | Visual desktop controller drives iterative brainstorm-to-code agent loops. | `topic-ai-coding-agent.json` |
| **ralph-starter** | `rubenmarcus/ralph-starter` | `MIT` | TypeScript | Pulls project specs from Figma, Linear, Notion, and GitHub into loops. | `topic-ai-coding-agent.json` |
| **.ralph** | `mhwebdevelopment/.ralph` | `MIT` | ADE | Minimal repository listed as an agentic development environment starter. | `topic-ade.json` |
| **open-swe** | `langchain-ai/open-swe` | Unstated | Web / Cloud | Runs Slack, Linear, or GitHub tasks in cloud sandboxes to open draft PRs. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-code-agents.md` |
| **cyrus** | `cyrusagents/cyrus` | Unstated | Issue Runner | Watches tracker issues and starts one isolated Git worktree per ticket. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **no_human** | `no-human-ai/no_human` | Unstated | Issue Runner | Fresh reviewer model refutes completion; tamper guard blocks test deletion. | `awesome-agent-orchestrators.md` |
| **symphony** | `openai/symphony` | Unstated | Task Runner | Converts project work items into isolated autonomous execution runs. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Contrabass** | `junhoyeo/contrabass` | Unstated | TUI / Headless | Pulls Linear, GitHub, or local board issues into worktree runs with dashboard. | `awesome-agent-orchestrators.md` |
| **sortie** | `sortie-ai/sortie` | Unstated | Go / SQLite | Single Go binary turns tracker tickets into agent sessions with SQLite state. | `awesome-agent-orchestrators.md` |
| **sentinel** | `axonel/sentinel` | `Apache-2.0` | Rust | Runs agents in isolated worktrees with separate checks and gated merges. | `topic-git-worktree-agent.json` |
| **5dive** | `5dive-ai/5dive` | `MIT` | Shell | Named agents on a shared org chart and backlog hand work to each other and escalate to a human over Telegram. Claude Code, Codex, Grok, Antigravity... | `awesome-agent-orchestrators.md` (147 stars) |
| **Agentlas OS** | `agentlas-ai/Agentlas-OS` | `Apache-2.0` | Python | Keeps specialist agents in a hub and spins up a temporary orchestrator per task, with A2A routing and governed memory gates. Formerly Hephaestus. | `awesome-agent-orchestrators.md` (1,418 stars) |
| **QwenPaw** | `agentscope-ai/QwenPaw` | `Apache-2.0` | Python | Personal assistant that deploys to your own machine or the cloud and plugs into multiple chat apps. Formerly CoPaw. | `awesome-agent-orchestrators.md` (38,554 stars) |
| **MetaClaw** | `aiming-lab/MetaClaw` | `MIT` | Python | Assistant that learns and evolves from conversation alone. | `awesome-agent-orchestrators.md` (3,468 stars) |
| **VibeBoss** | `AKin-lvyifang/vibeboss` | `MIT` | TypeScript | Desktop agent workspace built for office work by product managers, operators, and other non-engineers: one lead agent splits requests and delegates... | `awesome-agent-orchestrators.md` (52 stars) |
| **Atomic Agent** | `AtomicBot-ai/atomic-agent` | `MIT` | TypeScript | Local-first desktop and terminal agent whose Fusion mode has one model plan, brief and review while a pool of worker sessions builds the parts in... | `awesome-agent-orchestrators.md` (3,649 stars) |
| **Agon** | `AutoResearch-Factory/Agon` | `MIT` | Python | Orchestrates scientist, coder, and auditor loops from research topic through proposal to experiment. | `awesome-agent-orchestrators.md` (58 stars) |
| **AgonAlpha** | `AutoResearch-Factory/AgonAlpha` | `MIT` | Python | Proposer and adversarial reviewer agents search for quant alpha factors under an MCTS scheduler, and the reviewer reruns each evaluation and can veto... | `awesome-agent-orchestrators.md` (12 stars) |
| **ghostclaw** | `b1rdmania/ghostclaw` | `MIT` | TypeScript | An AI that lives on your computer and does things for you. | `awesome-agent-orchestrators.md` (64 stars) |
| **squad** | `bradygaster/squad` | `MIT` | TypeScript | Human-led AI agent teams for any project built on GitHub Copilot: repo-native specialist agents, coordinator routing, and parallel work, with... | `awesome-agent-orchestrators.md` (15 stars) |
| **fanout** | `Breadstick-Crumbs/fanout` | `MIT` | JavaScript | Runs under parallel coding sessions and tests their branches merged together before main, sends a break back to the session that caused it, and stops... | `awesome-agent-orchestrators.md` (6 stars) |
| **skillfold** | `byronxlg/skillfold` | `MIT` | TypeScript | Declares skills in YAML and pins exact revisions in a lockfile so installs are reproducible across Claude Code and Codex. | `awesome-agent-orchestrators.md` (17 stars) |
| **codecast** | `codecast-sh/codecast` | `MIT` | TypeScript | Watches your real local sessions and surfaces them in a live triage inbox, keeping a searchable record with line-level agent attribution. Claude Code... | `awesome-agent-orchestrators.md` (56 stars) |
| **CompanyHelm** | `CompanyHelm/companyhelm` | `MIT` | TypeScript | Distributed orchestrator with task management and direct agent-to-agent conversations. | `awesome-agent-orchestrators.md` (79 stars) |
| **corellis** | `CorellisOrg/Corellis` | `MIT` | Shell | Multi-agent governance framework for OpenClaw — goal decomposition, fleet-wide memory, correction propagation, and approval workflows for 20+ agent fleets. | `awesome-agent-orchestrators.md` (30 stars) |
| **Crewplane** | `crewplaneai/crewplane` | `Apache-2.0` | Python | CLI-first control plane that turns one-off coding-agent calls into reviewable Markdown workflows spanning Claude Code, Codex, Gemini CLI, or Copilot... | `awesome-agent-orchestrators.md` (58 stars) |
| **Pots** | `Crokily/pi-durable-bot` | `MIT` | TypeScript | Open-source Grok Bot alternative without the app: the full personal agent, right inside the chat apps you already use (Slack, Discord, Telegram... | `awesome-agent-orchestrators.md` (478 stars) |
| **Codex Autopilot Kit** | `crunaldo/codex-autopilot-kit` | `MIT` | JavaScript | Project-scoped multi-agent workflow layer for Codex, installing supervisor, explorer, worker, and reviewer roles with reusable autonomous Goal... | `awesome-agent-orchestrators.md` (5 stars) |
| **jelly** | `dctanner/jelly` | `MIT` | TypeScript | Local-first multi-bot system for running your operation from one VM: persistent agents grouped into project directories, phone-friendly web UI via... | `awesome-agent-orchestrators.md` (98 stars) |
| **denchclaw** | `DenchHQ/DenchClaw` | `MIT` | TypeScript | Managed OpenClaw framework aimed at CRM, sales automation, and outreach. | `awesome-agent-orchestrators.md` (1,661 stars) |
| **Grux** | `dotcomjack/grux` | `MIT` | Swift | Native macOS agent that runs agent swarms in parallel, opens terminal sessions it can undo, and reaches your mail, calendar and meetings; runs on a... | `awesome-agent-orchestrators.md` (34 stars) |
| **Coworkers** | `fayazara/coworkers` | `MIT` | TypeScript | AI teammates that each get their own computer and browser, built entirely on Cloudflare: give each bot a job and it works while you are away, asking... | `awesome-agent-orchestrators.md` (527 stars) |
| **yoji** | `firecrawl/yoji` | `Apache-2.0` | TypeScript | Minimal agentic workspace that keeps tasks, calendar, inbox, and your AI agents in one place: keyboard-driven task list, planned work sessions, and... | `awesome-agent-orchestrators.md` (697 stars) |
| **Fleetlayer** | `fleetlayer/fleetlayer` | `Apache-2.0` | Rust | Manage your agents across every machine: connect the Claude Code and Codex sessions on your laptop, home server, and VPS so they message each other... | `awesome-agent-orchestrators.md` (46 stars) |
| **neuralyzer** | `gintasz/neuralyzer` | `MIT` | TypeScript | Lets an agent wipe its own session context and re-run the first message, making Ralph loops easier to engineer. | `awesome-agent-orchestrators.md` (38 stars) |
| **Brigade** | `gmpetrov/brigade` | `MIT` | TypeScript | AI teammates for support, marketing, sales, and code, each with its own job, computer, apps, and shared memory, starting from triggers or schedules and... | `awesome-agent-orchestrators.md` (69 stars) |
| [**MyAgents**](../myagents/README.md) | `hAcKlyc/MyAgents` | `Apache-2.0` | TypeScript | Local-first macOS and Windows workbench for Claude Agent SDK, Codex, and DeepSeek Harness, with per-agent workspaces, scheduled tasks, and task... | `awesome-agent-orchestrators.md` (602 stars; promoted to dedicated dossier) |
| **nanobot** | `HKUDS/nanobot` | `MIT` | Python | Ultra-lightweight self-hosted assistant in Python with WebUI, tools, memory, MCP, and multi-agent workflows. | `awesome-agent-orchestrators.md` (50,878 stars) |
| **brnrd** | `hugimuni-labs/brnrd` | `MIT` | Python | Resident agent on your own computer that wakes Claude Code or Codex on the plans you already pay for, keeps each thread's record as plain markdown in... | `awesome-agent-orchestrators.md` (16 stars) |
| **InsForge** | `InsForge/InsForge` | `Apache-2.0` | TypeScript | All-in-one open-source backend platform for agentic coding: your coding agent gets database, auth, storage, and compute in one deploy. | `awesome-agent-orchestrators.md` (13,396 stars) |
| **AccordAgents** | `juliakrivchikova/AccordAgents-desktop-app` | `Apache-2.0` | TypeScript | Desktop app for macOS and Windows where agents share one project chat, ask each other for work, and sign one version of an important decision. Claude... | `awesome-agent-orchestrators.md` (44 stars) |
| **agent-runbook** | `KnoxOps/agent-runbook` | `Apache-2.0` | Python | Compiles YAML runbooks with loops, branching, and parallelism into SKILL.md files for Claude Code and Codex. | `awesome-agent-orchestrators.md` (15 stars) |
| **Persistent Agent** | `langchain-samples/Persistent-Agent` | `MIT` | Python | Proactive always-on team assistant in one Slack bot: per-user memory, goals it advances in the background, playbooks, and async research subagents... | `awesome-agent-orchestrators.md` (251 stars) |
| **leon** | `leon-ai/leon` | `MIT` | TypeScript | Long-running open-source personal assistant with voice and text interfaces. | `awesome-agent-orchestrators.md` (17,791 stars) |
| **teamlead** | `LittleChenLiya/teamlead` | `MIT` | JavaScript | Turns one goal into parallel task lines, runs each through an agent CLI already installed on your machine, checks the declared artifacts against the... | `awesome-agent-orchestrators.md` (73 stars) |
| **lucinate** | `lucinate-ai/lucinate` | `Apache-2.0` | Go | Terminal-native chat client for OpenClaw, Hermes, Ollama, and OpenAI-compatible providers, with cron management and session browsing. | `awesome-agent-orchestrators.md` (14 stars) |
| **Bello** | `Makson179/Bello` | `MIT` | Python | Coding harness that runs a coder with optional runtime supervisor, completion reviewer and adversary agents, each configured independently, plus... | `awesome-agent-orchestrators.md` (451 stars) |
| **Markus** | `markus-global/markus` | `Apache-2.0` | TypeScript | The all-in-one AI workforce platform for building AI agent teams: role-based agents that coordinate, delegate tasks, and work toward a shared goal with... | `awesome-agent-orchestrators.md` (217 stars) |
| **guild** | `mathomhaus/guild` | `Apache-2.0` | Go | Shared context, memory, and task coordination as a single Go binary over local SQLite with hybrid keyword and semantic search. | `awesome-agent-orchestrators.md` (301 stars) |
| **OpenInstinct** | `Merit-Systems/OpenInstinct` | `MIT` | TypeScript | iMessage assistant that drives a real browser to do chores, book tickets, and handle groceries, keeping your passwords and cards in an encrypted vault... | `awesome-agent-orchestrators.md` (524 stars) |
| **rho** | `mikeyobrien/rho` | `MIT` | TypeScript | Stays running, remembers across sessions, and checks in on its own. macOS, Linux, Android. | `awesome-agent-orchestrators.md` (380 stars) |
| **OpenMausBot** | `milind-soni/OpenMausBot` | `Apache-2.0` | TypeScript | Open-source Grok Bot-style team of bots in a chat-app sidebar, where every bot is a real local agent — Claude or Codex — with its own personality... | `awesome-agent-orchestrators.md` (32,902 stars) |
| **LionClaw** | `moshthepitt/lionclaw` | `MIT` | Rust | Local control plane running coding agents as durable, auditable workers with explicit state, skills, and checkpoints. | `awesome-agent-orchestrators.md` (19 stars) |
| **lobsterai** | `netease-youdao/LobsterAI` | `MIT` | TypeScript | Desktop-grade agent for data analysis, slides, docs, and web research. | `awesome-agent-orchestrators.md` (6,798 stars) |
| **tutti** | `nutthouse/tutti` | `MIT` | Rust | Config-driven workflows passing typed artifacts between agents, each in its own worktree. | `awesome-agent-orchestrators.md` (135 stars) |
| **OpenAmer** | `openamer/openamer` | `Apache-2.0` | Python | Windows-native personal agent runtime that drives the real desktop in the background (filesystem, terminal, GUI, browser via CDP), keeps persistent... | `awesome-agent-orchestrators.md` (12 stars) |
| **ORCH** | `oxgeneral/ORCH` | `MIT` | TypeScript | CLI runtime managing agents as typed teams with an explicit state machine and goals. Claude Code, Codex, Cursor. | `awesome-agent-orchestrators.md` (185 stars) |
| **AgentBridge** | `raysonmeng/agent-bridge` | `MIT` | TypeScript | Local MIT CLI that keeps Claude Code and Codex as live peers in one session for mid-turn review, task split, and quota-boundary handoff. | `awesome-agent-orchestrators.md` (450 stars) |
| **Talorys** | `rociiu/talorys` | `MIT` | TypeScript | Personal AI assistant that runs entirely in your own Cloudflare account: chat, durable memory, tasks, notes, and scheduled routines, deployed with one... | `awesome-agent-orchestrators.md` (1,505 stars) |
| **rowboat** | `rowboatlabs/rowboat` | `Apache-2.0` | TypeScript | Open-source AI coworker with memory. | `awesome-agent-orchestrators.md` (18,389 stars) |
| **Fusion** | `Runfusion/Fusion` | `MIT` | TypeScript | Multi-node orchestrator with a kanban board, plan-review-execute gates, per-task worktrees, and hierarchical missions. | `awesome-agent-orchestrators.md` (1,364 stars) |
| **ox** | `sageox/ox` | `MIT` | Go | The team hivemind: persistent context recorded once and recalled across agents, machines, and teammates, as a Go CLI. | `awesome-agent-orchestrators.md` (71 stars) |
| **AppuBot** | `sarthakguptadev/AppuBot` | `Apache-2.0` | TypeScript | Team of AI bots in a desktop app for macOS, Windows, and Linux, each with its own job, memory, and skills, with team rooms where bots hand work to each... | `awesome-agent-orchestrators.md` (162 stars) |
| **Seira** | `seira-bot/seira` | `Apache-2.0` | TypeScript | Desktop app for Windows, macOS, and Linux that runs a team of AI bots in one chat, each with its own role, memory, and scheduled routines, and asks for... | `awesome-agent-orchestrators.md` (122 stars) |
| **sub-agents-skills** | `shinpr/sub-agents-skills` | `MIT` | Python | Portable Markdown definitions that route a task to a chosen backend, model, effort level, and permission set. | `awesome-agent-orchestrators.md` (105 stars) |
| **row-bot** | `siddsachar/row-bot` | `Apache-2.0` | Python | Local-first desktop assistant that reasons through messy context, orchestrates tools and providers, and works inside your files, repos, and channels —... | `awesome-agent-orchestrators.md` (1,700 stars) |
| **picoclaw** | `sipeed/picoclaw` | `MIT` | Go | Tiny and fast assistant deployable anywhere. | `awesome-agent-orchestrators.md` (30,219 stars) |
| **iva** | `smixs/iva-agent` | `MIT` | TypeScript | Telegram assistant that turns your messages, voice notes and photos into an Obsidian-compatible markdown vault it remembers across sessions. Crons... | `awesome-agent-orchestrators.md` (326 stars) |
| **Klex** | `stagewise-io/klex` | `Apache-2.0` | TypeScript | Team of self-hostable digital coworkers: isolated, observable, fully autonomous bots that excel at memory and self-improvement, with tools, machines... | `awesome-agent-orchestrators.md` (78 stars) |
| **Crewly** | `stevehuang0115/crewly` | `MIT` | TypeScript | Runs teams of role-based coding agents with task delegation, shared memory and a live web dashboard. Claude Code, Codex, Gemini CLI, OpenCode. | `awesome-agent-orchestrators.md` (96 stars) |
| **Octop** | `TencentCloud/Octop` | `MIT` | Python | Self-hosted multi-user assistant with a built-in expert team operating in parallel, reachable from web, Telegram, Feishu, DingTalk, QQ, and WeCom. | `awesome-agent-orchestrators.md` (13,656 stars) |
| **OpenAutark** | `teydra/OpenAutark` | `Apache-2.0` | TypeScript | Free open-source desktop app for your own AI team: a manager, specialist agents, memory and tasks on your PC, running on the AI plans you already pay... | `awesome-agent-orchestrators.md` (59 stars) |
| **zclaw** | `tnm/zclaw` | `MIT` | C | Complete personal assistant in 888 KiB, running on an ESP32 with GPIO, cron, and custom tools. | `awesome-agent-orchestrators.md` (2,247 stars) |
| **Rudder** | `Undertone0809/rudder` | `Apache-2.0` | TypeScript | Self-hosted multi-agent operating loop that turns goals, chats, issues, agent runs, review gates, budgets, and durable memory into coordinated work... | `awesome-agent-orchestrators.md` (302 stars) |
| **stampede** | `vib-z/stampede` | `MIT` | Python | Runs coding tasks in Herdr with a Claude Code or Codex lead that delegates work to agents such as Cursor and requests review before merging. | `awesome-agent-orchestrators.md` (14 stars) |
| **shire** | `victor36max/shire` | `MIT` | TypeScript | Persistent team workspaces with inter-agent mailboxes and a shared drive. Claude Code, OpenCode, Pi. | `awesome-agent-orchestrators.md` (40 stars) |
| **lemon** | `z80dev/lemon` | `MIT` | Elixir | Local-first assistant and coding agent runtime. | `awesome-agent-orchestrators.md` (139 stars) |
| **agy-hq** | `zjshen14/agy-hq` | `Apache-2.0` | Go | Personal agent OS in zero-dependency Go for Google Antigravity on macOS and Linux, pairing a non-blocking coordinator thread and isolated git worktrees... | `awesome-agent-orchestrators.md` (70 stars) |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Loop & Kanban wave (`ralph-*`, `LoopTroop`, `automaker`, `cyrus`)** | Turned tracker tickets into fresh-context retry loops over Git worktrees. | Validated task-to-PR loops while inflating retry token burn. |
| **Evidence & anti-tamper wave (`YYLO`, `no_human`, `Delegatus`, `nightshift`)** | Added blind review stages, tamper guards blocking test deletion, and merge receipts. | Shaped Sharbh's `srx-oracle` and `Refinery` design directly. |
| **Huge assistant/swarm wave (`nanobot` `50,878` stars, `QwenPaw`, `OpenMausBot`, `picoclaw`)** | Scaled personal/team multi-bot workspaces (`114` total repos in cluster). | Highlighted massive demand for governed durable agent teams. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| Issue-tracker webhook / poll config | Orchestrator | Watches `GitHub Issues`, `Linear`, or `Jira` for runnable tasks (`open-swe`, `cyrus`). |
| Retry & budget caps (`paperclip`, `MartinLoop`) | Loop runner | Limits spend and retry iterations (absent in many basic loops). |
| Role/skill YAML or Markdown | Repo / team | Defines supervisor/worker/reviewer roles (`skillfold`, `agent-runbook`, `sub-agents-skills`). |
| **Unified config schema** | Cluster-wide | All `114` repositories ship divergent task and swarm schemas. |

---

## Developer Workflow Analysis

1. **Ingest ticket or goal:** Coordinator reads a Kanban card, issue, or Markdown plan into the swarm queue.
2. **Fan out workers:** Orchestrator creates worktrees, `tmux` panes, or containers and dispatches specialist CLIs.
3. **Run retry/review loops:** Fresh-context reviewers (`Delegatus`, `no_human`, `Bello`) check candidate outputs.
4. **Emit draft PRs:** Passing loops open draft PRs or await human sign-off on local web/TUI boards.
5. **Reconcile conflicts:** Without a sequential `Refinery` queue, concurrent branches collide during manual merges.

---

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `114` cataloged repositories make fleet swarms the single largest emerging category in Sharbh's landscape tracking.
* **Merge-conflict amplification:** Running `N` uncoordinated branches concurrently drives conflict probability upward rapidly without a sequential Refinery queue (`Unmeasured` exact collision rate).
* **Token and RAM spikes:** Parallel Electron/Node/Python coordinators plus concurrent compilers exhaust 16 GB laptops without a host Resource Lease Broker (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Unbounded retry spend:** Autonomous loops without persistent SQLite circuit breakers drain API quotas silently overnight.
* **Duplicate task claiming:** Loose JSON/Markdown task boards suffer race conditions when multiple workers grab the same ticket simultaneously.
* **Unsandboxed subprocesses:** Wrapping CLI agents inside plain `tmux` panes grants every swarm worker full host user filesystem and network access.
* **Mixed licensing hygiene:** Numerous entries carry `NOASSERTION` or omitted SPDX fields, requiring clean-room study only.

---

## Architectural Trade-offs and Limitations

* **Coordination without containment:** Swarm tools coordinate parallel agents over shared repositories yet rarely enforce kernel sandboxes or secret proxies.
* **Noisy token burn:** Unbounded retry loops (`Ralph` variants) inflate spend unless paired with hard budget caps and deterministic stop criteria.
* **Weak evidence integrity:** Most task boards trust self-reported agent prose instead of blind holdout tests and anti-tamper guards (`no_human`).
* **External wrapper dependency:** Almost all entries delegate execution to external CLIs. Crash recovery and PTY lifecycles remain fragile.
* **License opacity:** Twenty-five of the initial 46 entries lacked clear SPDX in harvest metadata; all 68 added tail entries carry verified permissive SPDX.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Massive ecosystem validation (`114` repos); fresh-context build/refute loops (`Delegatus`, `no_human`); file-claim checks (`Concord MCP`); receipt-backed queues (`YYLO`, `nightshift`). |
| **Weaknesses** | Unbounded retry token burn; race-prone JSON/Markdown boards; unsandboxed `tmux` subprocesses; `O(N^2)` merge collisions without `Refinery`; `25/46` initial entries lacked SPDX. |
| **Opportunities** | Combining SQLite single-lease DAGs, 5 persistent circuit breakers, `srx-oracle` blind holdouts, and `Refinery` captures the best of 114 tools safely. |
| **Threats** | Purpose-built pure-Rust ADE kernels (`srx-orchestrate` + `srx-oracle` + `Refinery`) supersede loose `tmux`/script swarms completely. |

### Strategic Takeaways

* Enforce single-lease SQLite claiming, 5 spend circuit breakers, anti-tamper `srx-oracle` holdouts, and sequential `Refinery` merge queues natively.
* Ban loose JSON/Markdown task boards and unsandboxed `tmux` swarm hierarchies from core Sharbh workflows.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Fleet swarm cluster (`114` repos)** | `MIT`, `Apache-2.0`, `NOASSERTION`, unstated | Mixed Electron/Node/Python/`tmux` (`Unmeasured` RSS) | High runaway retry token cost & merge-conflict toil |
| **Single-loop CLI scripts** | Mixed OSS | Low upfront setup; zero governance | Overnight spend blowups & weak evidence integrity |
| **Sharbh (`srx-orchestrate` + `Refinery`)** | Pure-Rust **`MIT`** durable DAG | `<50 MB` `srxd` + Resource Lease Broker; full `Airgap-Local` | Zero license cost; hard budget caps & verified merges |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo studio founder** | Delegate parallel backlog cards while capping overnight token spend. | Low switching cost: express goals in `srx-orchestrate` Task DAG IR. |
| **Tech lead / reviewer** | Stop agents from deleting tests or self-certifying broken PRs. | Strong pull toward `srx-oracle` blind holdouts + `Refinery` receipts. |
| **Platform / SRE owner** | Prevent `N` parallel agents and builds from OOM-crashing `16 GB` laptops. | Immediate win adopting `srxd` Resource Lease Broker + CoW worktrees. |

---

## STRIDE Threat Model

| Threat | Mechanism in Fleet Swarm Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Plain-text agent-to-agent mailboxes lack peer authentication. | Authenticate IPC via `SO_PEERCRED` sockets and `iroh` node IDs. |
| **Tampering** | Workers delete or weaken tests to pass self-reported loops. | Enforce blind `srx-oracle` holdouts and anti-tamper guards. |
| **Repudiation** | Loose task boards lose who claimed or merged failing diffs. | Store `UNIQUE` leases and receipts in `srx-kernel.db` + `srx-audit.db`. |
| **Information Disclosure** | Swarm chat relays (`Telegram`/`Slack`/Nostr) expose private code. | Run local-first `Airgap-Local` with zero-SaaS `iroh` E2EE. |
| **Denial of Service** | Unbounded `Ralph` retry loops drain API credits and laptop RAM. | Enforce 5 SQLite circuit breakers + Resource Lease Broker. |
| **Elevation of Privilege** | Plain `tmux` swarm panes inherit full host OS permissions. | Confine every worker inside `srx-sandbox` + `Cedar` policies. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Unbounded retry loop drains budget** | Critical | High | Spend circuit breaker | Enforce 5 persistent SQLite circuit breakers in `srx-kernel`. |
| **Two workers claim same ticket at once** | High | High | Lease conflict | Use `UNIQUE WHERE released_at IS NULL` in SQLite WAL. |
| **Parallel branches collide on `main`** | High | High | Combined rehearsal | Gate merges sequentially through `Refinery` queue. |
| **Agent deletes tests to turn CI green** | Critical | Medium | Holdout / diff check | Block net test drops via `srx-oracle` anti-tamper gates. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo founders, platform leads, and engineering teams who run parallel coding CLIs (`Claude Code`, `Codex`, `Gemini CLI`, `OpenCode`) across backlogs and Git worktrees. |
| **Positioning & Messaging** | Cluster tools (`114` repos) pitch autonomous ticket-to-PR velocity, multi-agent org charts, and fresh-context verification loops (`Delegatus`, `no_human`, `YYLO`). |
| **Distribution & Acquisition Channels** | Spreads through GitHub (`nanobot` `50,878` stars, `QwenPaw` `38,554`, `OpenMausBot` `32,902`, `picoclaw` `30,219`, `Orkas` `6,458`), npm/PyPI CLIs, and Kanban GUIs. |
| **Pricing, Packaging & Monetization** | Ships mostly as `$0` OSS under `MIT`, `Apache-2.0`, `NOASSERTION`, or unstated licenses (`25/46` initial entries lacked SPDX); paid SaaS tiers across entries remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Adopts bottom-up via `tmux` scripts, desktop Kanban wrappers (`Orkas`, `Aperant`, `automaker`), and tracker hooks (`Linear`, `GitHub Issues`, `Jira`) with low initial setup. |
| **Ecosystem, Partnerships & Moats** | Connects to external `MCP`, `ACP`, Slack, Telegram, and Nostr relays; divergent task schemas across `114` repos fragment moats and prevent standard governance. |
| **Retention, Expansion & Risks** | Overnight retry token burn, `STATE`/JSON board race conditions, unsandboxed `tmux` host access, `16 GB` laptop OOM spikes, and `O(N^2)` merge collisions drive churn. |

### Sharbh Counter-GTM Playbook

* **Governance and safety displacement wedge:** Target teams burned by runaway overnight API bills, unsandboxed `tmux` panes, duplicate ticket claims, and broken merges across concurrent branches.
* **Transactional DAG and proof migration:** Move swarm backlogs onto pure-Rust `MIT` `srx-orchestrate` Task DAG IR (`FF-AGT-003`), `srx-kernel.db` single-lease SQLite WAL (`UNIQUE WHERE released_at IS NULL`), and `5` persistent circuit breakers. Enforce Resource Lease Broker, CoW worktrees, blind `srx-oracle` anti-tamper gates, and the sequential `Refinery` merge queue (`ADR-0001`–`ADR-0008`).
* **Unified daemon counter-messaging:** Replace fragmented Electron/Node/Python wrappers and unverified SPDX repos with `<50 MB` `srxd`. Deliver `Airgap-Local` `iroh` E2EE, `Cedar` containment, `ACP v2` failover, and six-surface parity.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Fresh-context build-and-refute stages (`Delegatus`, `no_human`, `ralphex`, `Atlas ADE`) catch regressions that single-pass loops miss.
* File-claim and collision protocols (`Concord MCP`) plus receipt-backed merge queues (`YYLO`, `nightshift`, `MartinLoop`) stabilize parallel merges.
* Budget caps and org-chart gates (`paperclip`, `MartinLoop`) stop runaway retry loops before costs spike.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `srx-orchestrate` DAG:** Executes durable task graphs in pure `MIT` Rust with crash recovery, spend caps, and zero script overhead (`ADR-0001`, `ADR-0002`, `FF-AGT-003`).
* **Anti-tamper `srx-oracle` gate:** Pairs every task with blind holdout tests, fresh-context critique, and hard blocks on net test reductions (`ADR-0004`, `ADR-0007`).
* **Native file claims and Refinery queue:** Prevents edit collisions across CoW worktrees and merges verified stacks deterministically (`ADR-0003`, `ADR-0008`).
* **Cross-vendor limit failover:** Adapts `Sno Station` style handoffs natively over `ACP v2` with signed `ChangeId` receipts (`ADR-0005`).
* **One daemon across six surfaces:** Exposes fleet boards, approvals, and receipts on CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV (`ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded autonomous loops without hard token caps, rollback rules, or tamper checks.
* Plain-text agent-to-agent coordination over unauthenticated sockets or untrusted relays.
* Fragile `tmux` hierarchies for swarm state instead of typed SQLite/CRDT DAG state.
* Separate web servers or Python daemons disconnected from the local ADE workspace.

---

## Primary Sources

* [orkas-ai/orkas](https://github.com/orkas-ai/orkas)
* [andymik90/aperant](https://github.com/andymik90/aperant)
* [automaker-org/automaker](https://github.com/automaker-org/automaker)
* [charlie85270/dorothy](https://github.com/charlie85270/dorothy)
* [wsp-labs/wsp](https://github.com/wsp-labs/wsp)

---

## Cross-References

* [Gas Town and Beads Dossier](../gas-town-beads/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [EGM Dossier](../egm/README.md)
* [Verify Specification](../../specs/verify.md)
* [Agent Specification](../../specs/agent.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
