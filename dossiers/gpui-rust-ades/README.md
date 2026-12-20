# Rust and GPUI Desktop ADEs

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 44 Rust, GPUI, Flutter-plus-Rust, and Zig native ADEs, assistant daemons, and agent cockpits
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust (`GPUI`, `Tauri`, GNOME, native binaries), Dart/Flutter plus `Ghostty`, and Zig
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [sheprd-labs/sheprd](https://github.com/sheprd-labs/sheprd) | [gentleman-programming/gentle-shell-gpui](https://github.com/gentleman-programming/gentle-shell-gpui) | [bytesbay/pi-gpui](https://github.com/bytesbay/pi-gpui) | [joordih/krad-ade](https://github.com/joordih/krad-ade)
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `44` repositories (`MIT / Apache-2.0` + `NOASSERTION` / unstated) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Several tools expose daemon CLIs, YAML schedulers, or agent control APIs. |
| **TUI** | Partial | `construct`, `borg`, and assistant cores ship terminal UIs alongside daemons. |
| **Desktop GUI** | Strong | Most entries focus on native Rust, GPUI, Tauri, or GNOME desktop cockpits. |
| **IDE** | Minimal | `fastaf-ide`, `rustcode`, and `oximux` add rich Git or review views; none match full IDEs. |
| **Web** | Minimal | Select entries connect to remote web panes or browser relays. |
| **Mobile** | Partial | `noyce`, `zaivern-code`, `termotebackend`, and `zeron` cite phone control apps. |
| **Tablet** | None | No entry provides a dedicated tablet split layout. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Direct GPU shells (`GPUI` / `wgpu`):** Native Rust GUIs bypass Chromium and Electron completely to achieve low idle RSS and sub-16 ms frame times.
* **Embedded terminal + editor hybrids:** Several cockpits embed `alacritty_terminal` or `Ghostty` (`libghostty`) alongside worktree sidebars, diff viewers, and agent status lists.
* **Alternative native stacks:** Non-Rust entries explore Flutter + `Ghostty`, GNOME/GTK4, Tauri 2.0, and Zig native GUIs for desktop agent supervision.
* **Standalone scope limits:** Most repos stay single-surface desktop apps lacking persistent daemons (`srxd`), mobile/tablet attach, or formal `Cedar` sandboxing.

---

## Core Concepts and Technical Mechanisms

This cluster groups 44 native Rust, GPUI, and Zig agent workspaces that avoid Electron bloat. Their architecture informs Sharbh's `MIT` pure-Rust `srx-ui` shell, `srxd` daemon, and `srx-pty` core.

```mermaid
flowchart LR
    Gpu["GPU Canvas (GPUI / wgpu / Ghostty)"] --> Term["Embedded PTY Panes"]
    Gpu --> Tree["Worktree & Agent Status Sidebar"]
    Gpu --> Diff["Inline Diff Viewer"]
    Term --> Agents["External or Built-in Agents"]
    Tree --> Git["Git Worktree Manager"]
    Diff --> Git
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Sheprd** | `sheprd-labs/sheprd` | Unstated | Rust / GPUI | Native GPUI client for Herdr covers worktrees, splits, chat, and PR tracking. | `awesome-agent-orchestrators.md` |
| **Gentle Shell** | `gentleman-programming/gentle-shell-gpui` | Unstated | Rust / GPUI | Combines tiling panes, Git, terminals, generative UI, and an in-app browser. | `topic-ai-coding-agent.json` |
| **Pi GPUI** | `bytesbay/pi-gpui` | `MIT` | Rust / GPUI | Runs `pi` over RPC with one process per session and forkable session trees. | `awesome-cli-coding-agents.md`, `topic-ai-coding-agent.json` |
| **Krad ADE** | `joordih/krad-ade` | `Apache-2.0` | Rust / GPUI | Launches Claude Code, OpenCode, and Codex in one cross-platform GPUI app. | `topic-ade.json` |
| **construct** | `construct-worlds/construct` | `MIT` | Rust / TUI | Terminal fleet ADE adds fork/merge, Program Markdown, and generative widgets. | `awesome-cli-coding-agents.md`, `topic-ade.json` |
| **RustCode ADE** | `lhagfoss/rustcode` | `Apache-2.0` | Rust | Orchestrates five external agent CLIs alongside its own native agent loop. | `topic-ade.json` |
| **codemux** | `zeus-deus/codemux` | `NOASSERTION` | Rust | Provides a Rust ADE shell listed with minimal public technical description. | `topic-ade.json` |
| **TUICommander** | `sstraus/tuicommander` | `Apache-2.0` | Rust | Runs CLI agents in separate worktrees with wait and rate-limit sidebar tags. | `awesome-cli-coding-agents.md`, `topic-git-worktree-agent.json` |
| **oximux** | `nhtera/oximux` | `Apache-2.0` | Rust / macOS | Pairs parallel CLI agents in worktrees with detailed Git diff review views. | `topic-git-worktree-agent.json` |
| **alera** | `leynier/alera` | `MIT` | Dart / Rust / `Ghostty` | Pairs Flutter UI with Rust and `Ghostty` terminals without Electron overhead. | `topic-git-worktree-agent.json` |
| **rade** | `richard-plg/rade` | `MIT` | Rust / Linux | Runs agents in `Ghostty` panes and lets agents drive peers via `rade` CLI. | `topic-ade.json` |
| **Prometeu** | `prometeucorp/prometeu` | `MIT` | Rust | Runs parallel agent CLIs with isolated Git worktrees and diff review. | `awesome-agent-orchestrators.md`, `topic-git-worktree-agent.json` |
| **Zaivern Code** | `tacyan/zaivern-code` | `Apache-2.0` | Rust | Adds fleet alerts, mobile control, and line-level locks to avoid merge clashes. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |
| **noyce** | `noycedev/noyce` | `Apache-2.0` | Rust | Bundles parallel worktrees, diff review, pull requests, and phone remote control. | `topic-ade.json` |
| **agtk** | `rjprins/agtk` | `MIT` | Rust / GNOME | Personal native GNOME desktop workspace for parallel coding agents. | `topic-ade.json` |
| **crossbar** | `montanaflynn/crossbar` | `MIT` | Rust | ADE prototype designed to run agent teams across multiple projects. | `topic-ade.json` |
| **octiq-flow** | `kyson8101/octiq-flow` | Unstated | Rust | Rust repository tagged as ADE; harvest data includes no project description. | `topic-ade.json` |
| **Runner** | `yicheng47/runner` | `MIT` | Rust | Places native agent TUIs in split panes led by a crew lead agent. | `awesome-agent-orchestrators.md`, `topic-agentic-coding.json` |
| **the-pair** | `timwuhaotian/the-pair` | `Apache-2.0` | Rust | Pairs a read-only Mentor agent with an Executor to cross-check edits. | `topic-agentic-coding.json`, `topic-ai-coding-agent.json` |
| **animus-cli** | `launchapp-dev/animus-cli` | `NOASSERTION` | Rust | Runs multi-model dev teams with YAML workflows, daemon schedules, and MCP. | `topic-agent-orchestrator.json` |
| **Open Agent Team** | `noopher-ai/oat-agents` | `MIT` | Rust | Shows an entire agent team on one screen with single-key manual takeover. | `topic-git-worktree-agent.json` |
| **pinvou-agent** | `pinvou/pinvou-agent` | `MIT` | Rust | Desktop AI agent focused on local files, knowledge stores, and task deliverables. | `topic-coding-agent.json` |
| **ironclaw** | `nearai/ironclaw` | Unstated | Rust | Security-focused agent OS centered on privacy and extensible Rust plugins. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **zeroclaw** | `zeroclaw-labs/zeroclaw` | Unstated | Rust | Small autonomous assistant daemon designed for portable deployment. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **nullclaw** | `nullclaw/nullclaw` | Unstated | Zig | Compact autonomous assistant daemon implemented directly in Zig. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **Borg** | `adelphidata/borg` | Unstated | Rust | Runs unattended with default sandbox, self-heal, memory, and chat bridges. | `awesome-agent-orchestrators.md` |
| **Zeron** | `zeronsh/zeron` | `MIT` | Rust | Syncs coding agent sessions across machines over an always-on daemon. | `awesome-agent-orchestrators.md`, `awesome-agentic-ides.md`, `topic-coding-agent.json` |
| **InstaADE** | `insforge/instaade` | `MIT` | Rust | Connects menu-bar trays to remote `instabox` sandboxes across multiple ADEs. | `awesome-agent-orchestrators.md`, `topic-ade.json` |
| **Dodaios** | `dodaios/dodaios` | Unstated | Desktop / Voice | Combines voice chat, worktree agents, memory, and Ollama model routing. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md` |
| **FastAF** | `ksg98/fastaf-ide` | `Apache-2.0` | Rust / Tauri | Voice-first ADE uses local Whisper and Kokoro models to drive terminal agents. | `topic-ade.json` |
| **termotebackend** | `alisharjeell/termotebackend` | Unstated | Rust | Persistent multi-pane backend daemon for remote mobile control of agents. | `topic-ade.json` |
| **Hotline** | `1broseidon/hotline` | `Apache-2.0` | Rust | Self-hosted chat room for a team of agents you reach from desktop or phone, each with its own Linux computer in a container, plus scheduled jobs, voice... | `awesome-agent-orchestrators.md` (34 stars) |
| **Pontia** | `anthod0/pontia` | `Apache-2.0` | Rust | Browser dashboard with a Lead Bot that coordinates coding agents on your own machines and lets you monitor or take over their native sessions from... | `awesome-agent-orchestrators.md` (23 stars) |
| **CodeAny** | `codeany-ai/codeany` | `MIT` | Rust | Local-first desktop app for working with coding agents across projects and devices: run Claude Code, Codex, Gemini, OpenCode, Kimi, Cursor, and more... | `awesome-agent-orchestrators.md` (106 stars) |
| **Trek** | `dokyit/Trek` | `Apache-2.0` | Rust | Native desktop app for macOS, Windows and Linux that runs coding agents side by side in one inbox, optionally each in its own git worktree, and... | `awesome-agent-orchestrators.md` (38 stars) |
| **EvoFlux** | `evoelsewhere/evo-harness` | `Apache-2.0` | Rust | Local-first desktop workspace coordinating specialist AI agents across conversations, files, terminal, browser, Git, memory, and verification. | `awesome-agent-orchestrators.md` (17 stars) |
| **future-os** | `futuregene/future-os` | `MIT` | Rust | One agent everywhere (terminal, desktop, mobile, CLI, IM bots) with a built-in loop control plane: durable goals, event-sourced state, and verification... | `awesome-agent-orchestrators.md` (122 stars) |
| **Muxflow** | `gal064/muxflow` | `MIT` | Rust | Remote-first tmux IDE for desktop and Android: sessions stay in tmux on local or SSH hosts, with notifications when Claude Code, Codex, or Pi needs... | `awesome-agent-orchestrators.md` (131 stars) |
| **Vibe** | `govijr/Vibe` | `MIT` | Rust | Quiet, fast Rust editor for engineers and vibe coders with terminals, Git, coding agents, browser, iOS and Android simulators, and remote SSH in one... | `awesome-agent-orchestrators.md` (67 stars) |
| **MonoCode** | `hardbeat920/monocode` | `MIT` | Rust | Tauri desktop UI where tabs are agent sessions, running Claude Code, Codex, Cursor, Grok Build, OpenCode, Pi, omp, and fx on your existing... | `awesome-agent-orchestrators.md` (4,495 stars) |
| **Orchbee** | `i-need-token/orchbee` | `MIT` | Rust | Open-source app that runs coding agents side by side, each in its own terminal, in Sessions that keep running after the window closes and that its... | `awesome-agent-orchestrators.md` (52 stars) |
| **Dray** | `monorepo-labs/dray` | `Apache-2.0` | Rust | Native desktop app wrapping Claude Code, Codex, fx, and pi in a chat UI, with one worktree per session plus diff, PR, and issue panels and an embedded... | `awesome-agent-orchestrators.md` (190 stars) |
| **Rovai AI** | `murray17/rovai-ai` | `MIT` | Rust | Desktop and web workspace where persistent teams of Claude Code, Codex CLI, OpenCode, and Pi agents collaborate through shared conversations, task... | `awesome-agent-orchestrators.md` (297 stars) |
| **Skiff** | `solutionscay/skiff` | `MIT` | Rust | Desktop app where Skipper agents hand tasks to other agent sessions and track them in a ledger, with a Mission control view of the whole tree. A daemon... | `awesome-agent-orchestrators.md` (23 stars) |

---

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `44` tracked native desktop ADE repositories reflect strong industry momentum away from Electron wrappers.
* **Idle RSS advantage:** Native GPU Rust shells cut memory dramatically versus Chromium desktop apps (`Unmeasured` standardized matrix across all 44 entries; Sharbh targets `<50 MB` `srxd` idle RSS).
* **Cross-OS parity gaps:** macOS-first Metal/AppKit builds frequently lag Linux Wayland and Windows DirectX/ConPTY support.

---

## Security Posture, CVEs, and User Pain Points

* **Missing sandbox layer:** Fast native UIs rarely bundle OS confinement (`Landlock`/`seccomp`/Seatbelt), `Cedar` policies, or host credential-injecting egress proxies.
* **Rapidly shifting `gpui` APIs:** Upstream standalone `gpui` churns rapidly, creating compile and maintenance risk unless wrapped behind a narrow first-party trait.
* **License audit caution:** `NOASSERTION` and unstated entries cannot supply copied code to Sharbh's `MIT` core.
* **Single-process crash loss:** Shells without a decoupled daemon lose running agent PTYs whenever the GPU window crashes or updates.

---

## Architectural Trade-offs and Limitations

* **Heavy wrapper reliance:** Almost every desktop cockpit wraps external CLIs (`Claude Code`, `Codex`, `OpenCode`) instead of owning the agent kernel.
* **Fragmented GPU and OS support:** Several entries restrict builds to macOS, Linux GNOME, or `Ghostty` libraries. Windows, Web, Mobile, and TV stay uncovered.
* **Early maturity and sparse metadata:** Multiple repositories have minimal documentation, custom `NOASSERTION` licenses, or no clear SPDX declaration.
* **Incomplete security stack:** Outside `Borg` and `ironclaw`, few entries pair native UIs with fail-closed `Cedar` policy, OS sandboxes, and secret proxies.
* **Absent unified verification:** Cross-check pairs (`the-pair`) lack deterministic holdout test suites, `ChangeId` stacked diffs, and tamper-resistant merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Native Rust and GPUI clients prove fast, low-RSS multi-agent cockpits work without Electron.
* Line-level ownership locks (`Zaivern Code`), read-only Mentor review (`the-pair`), and single-key takeover (`oat-agents`) cut real failure rates.
* Local on-device voice loops (`FastAF` with Whisper and Kokoro) show practical hands-free control over parallel terminals.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party full stack:** Sharbh pairs native `MIT` Rust UI with `srx-pty`, `srx-agent`, `srx-editor`, `srx-sandbox`, and `srx-oracle`.
* **Six-surface reach:** One core daemon serves CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV over `iroh` P2P.
* **Adversarial verification built in:** Extends `the-pair` style cross-checks with blind holdout tests and `SARIF 2.1.0` receipts.
* **Zero-config local voice:** Integrates local Whisper or Parakeet STT with Kokoro TTS inside `srx-voice` across desktop and mobile.
* **Strict license hygiene:** Compiles exclusively against allowlisted permissive crates with no unstated or `NOASSERTION` dependencies.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-OS native UIs that drop Windows, Linux, Web, Mobile, or SSH TUI users.
* Thin GUI shells that leave external agent CLIs unsandboxed with full host privileges.
* Separate daemon backends that break session continuity across desktop and phone.
* Ad-hoc line locks disconnected from CoW worktrees and deterministic merge queues.

---

## Primary Sources

* [sheprd-labs/sheprd](https://github.com/sheprd-labs/sheprd)
* [gentleman-programming/gentle-shell-gpui](https://github.com/gentleman-programming/gentle-shell-gpui)
* [bytesbay/pi-gpui](https://github.com/bytesbay/pi-gpui)
* [joordih/krad-ade](https://github.com/joordih/krad-ade)
* [construct-worlds/construct](https://github.com/construct-worlds/construct)

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [Conductor Dossier](../conductor/README.md)
* [Superset and Paradev Dossier](../superset-paradev/README.md)
* [UI ADR](../../adr/0001-ui.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
