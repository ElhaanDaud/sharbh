# Rust and GPUI Desktop ADEs

* **Category:** Section 2. Agentic Development Environments, Worktree Orchestrators and Multi-Agent Workspaces
* **Cluster Scope:** 31 Rust, GPUI, Flutter-plus-Rust, and Zig native ADEs, assistant daemons, and agent cockpits
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust (`GPUI`, `Tauri`, GNOME, native binaries), Dart/Flutter plus `Ghostty`, and Zig
* **Sharbh Verdict:** **Supersede**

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

---

## Core Concepts and Technical Mechanisms

This cluster groups 31 native Rust, GPUI, and Zig agent workspaces that avoid Electron bloat. Their architecture informs Sharbh's `MIT` pure-Rust `srx-ui` shell, `srxd` daemon, and `srx-pty` core.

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

## Cross-References

* [Zed Dossier](../zed/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [Conductor Dossier](../conductor/README.md)
* [Superset and Paradev Dossier](../superset-paradev/README.md)
* [UI ADR](../../adr/ui.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
