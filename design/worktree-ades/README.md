# Worktree-Centric ADEs and Mobile Remote Bridges

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 57 desktop worktree ADEs, multi-account hubs, and mobile/chat remote-control bridges
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** TypeScript (Electron/Tauri/Web), Swift, Rust, Go, C# (.NET/Avalonia), Dart, Java, and chat bots
* **Sharbh Verdict:** **Supersede**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Several tools expose launch helpers or headless hosts beside desktop apps. |
| **TUI** | Minimal | `kun` and a few host tools include optional TUI modes. |
| **Desktop GUI** | Strong | Desktop worktree managers form the core of this 57-repo cluster. |
| **IDE** | Minimal | Most entries add diff viewers and file previews rather than full LSP editors. |
| **Web** | Partial | `vibe-tree`, `jean`, `kite`, `imcodes`, `multicc`, and `moonfold` offer web UIs. |
| **Mobile** | Strong | Over fifteen entries ship phone companions, QR pairing, or chat bridges. |
| **Tablet** | Minimal | `sozoro` names iPad explicitly; other tablet views rely on responsive web UIs. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

---

## Core Concepts and Technical Mechanisms

This cluster groups 57 desktop worktree orchestrators, mobile-first ADEs, and chat remote bridges. Every entry informs Sharbh's clean-room CoW worktree engine, cross-device `iroh` control plane, and `srx-ui` shell.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Arbor** | `penso/arbor` | Unstated | Desktop | Native desktop wrapper focused strictly on worktrees, terminals, and diffs. | `awesome-ade.md` |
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

---

## Architectural Trade-offs and Limitations

* **Heavy TypeScript runtime overhead:** Over half of this cluster ships Electron or Node desktop wrappers that inflate idle RSS past several hundred megabytes.
* **Duplicated remote relay stacks:** Many entries build bespoke mobile bridges (`Telegram`, `Feishu`, `QR relays`) with uneven end-to-end encryption models.
* **Shallow worktree isolation:** Standard `git worktree` checkouts share disk copies slowly on large repos and omit OS sandbox confinement.
* **No full editor or verification core:** Diff panels let users read patches without integrated `ropey` editing, blind holdout tests, or `ChangeId` stacks.
* **License gaps:** Twenty-two entries omit explicit SPDX licenses in harvest metadata, and three carry `NOASSERTION`.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* One-key notch approvals (`Perch`), usage-limit handoffs (`Moonfold`, `Friday`, `Yardlet`), and task continuity (`MultiCC`) eliminate real daily friction.
* Encrypted zero-account remote bridges (`Afar`, `Octopus`) prove safe mobile control without mandatory SaaS logins.
* Local service launchers (`lpm`), screenshot markup (`Ignite`), and cost headroom bars (`Caprock`) refine operator ergonomics.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Instant CoW worktrees:** Uses `APFS clonefile` and Linux `FICLONE` snapshots tied to `jj` `ChangeId` revisions inside `srx-vcs`.
* **Built-in `iroh` P2P remote control:** Replaces fragile Telegram relays with end-to-end encrypted QR pairing across Web, Mobile, Tablet, and TV.
* **Zero Electron bloat:** Delivers native `MIT` Rust UI backed by `<15 MB` base RSS `srxd` and crash-isolated `srx-pty` sessions.
* **Native policy and limit failover:** Enforces `Cedar` holds on risky calls and swaps providers smoothly while preserving worktree state.
* **Integrated verification gate:** Separates agent exit codes from human and `srx-oracle` sign-off (`iCode Workbench` lesson) with signed receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron-heavy desktop shells duplicating browser engines per window.
* Third-party chat SaaS relays required to approve local code changes from a phone.
* Unsandboxed worktree checkouts that leave user dotfiles and SSH keys exposed.
* Fragile multi-account scraping or unverified `NOASSERTION` runtime dependencies.

---

## Cross-References

* [Conductor Dossier](../conductor/README.md)
* [Superset and Paradev Dossier](../superset-paradev/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Orca Dossier](../orca/README.md)
* [GitButler Dossier](../gitbutler/README.md)
* [Collaboration Specification](../../specs/collab.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
