# Athas

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** `https://github.com/athasdev/athas` (`athasdev/athas`, `https://athas.dev`)
* **Access & License:** **Open Source (Copyleft)** (`AGPL-3.0`; incompatible with Sharbh `MIT` core)
* **Language / Stack:** **Rust**, **GPUI** (rewritten from Tauri and React), **ACP**, **LSP**, Docker / SSH / cloud sandboxes
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `athasdev/athas` | SPDX `AGPL-3.0` | release `v0.21.3` | stars `3,359` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches editor and remote sandbox targets. No standalone terminal multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal user interface. |
| **Desktop GUI** | Native (GPUI) | Cross-platform GPU-rendered native desktop app written in Rust. |
| **IDE** | Full | Includes editor buffers, Vim keybindings, LSP, Git source control, Markdown preview, and terminal. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Tauri-to-GPUI rewrite:** Athas migrated away from Tauri and React to native Rust with GPUI. This rewrite cut memory use and sped up project load times.
* **Native ACP integration:** Athas uses `ACP` to connect `GitHub Copilot`, `Claude Code`, `Gemini CLI`, `OpenAI`, and local `Ollama` models.
* **Multi-target execution:** Operators run commands and tests locally, in Docker containers, over SSH, or inside cloud sandboxes (`E2B`, `Daytona`, `Boat`).
* **Core IDE ergonomics:** Built-in features cover Vim modal keys, LSP diagnostics, Git panels, Markdown previews, integrated terminals, and a command palette.

---

## Architectural Trade-offs and Limitations

* **Copyleft license barrier:** `AGPL-3.0` bars code reuse inside Sharbh's `MIT` core. Clean-room reimplementation is mandatory.
* **Desktop-only surface:** Athas ships a GPUI desktop app without TUI, Web, Mobile, Tablet, or TV interfaces.
* **No persistent session daemon:** Integrated terminals remain tied to editor windows rather than a crash-isolated multiplexer daemon.
* **External sandbox reliance:** Container and cloud backends add setup friction without default host Seatbelt, Landlock, or `WASI 0.3` confinement.
* **Missing orchestrator plane:** Athas focuses on single-editor agent panels rather than CoW worktree DAGs, `ChangeId` stacked diffs, and blinded `srx-oracle` gates.

---

## How Sharbh Surpasses or Uses This

### What Makes Athas Effective Today

* Shows that a shift from Tauri and React to pure Rust and GPUI cuts idle RAM and load time.
* Connects multiple agent CLIs and local models cleanly over the open `ACP` protocol.
* Supports local, Docker, SSH, and cloud sandbox execution targets inside one lightweight editor.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Permissive `MIT` core across six surfaces:** Sharbh delivers `MIT` pure-Rust clients on CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.
* **Decoupled `srxd` daemon:** `srx-pty` and `srx-editor` survive UI crashes, upgrades, and SSH disconnects across every client surface.
* **Built-in kernel sandboxes:** Seatbelt, Landlock, `seccompiler`, and `Cedar` policies enforce isolation locally before optional micro-VM or remote targets.
* **Parallel agent orchestration:** Sharbh integrates CoW worktrees, `ChangeId` stacked diffs, `srx-oracle` verification, and P2P collaboration directly into the IDE.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing that blocks permissive embedding and clean commercial adoption.
* Desktop-only reach with zero TUI, Web, Mobile, Tablet, or TV clients.
* Window-bound terminal lifetimes and missing first-class multi-agent DAG orchestration.

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [ACP Dossier](../acp/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
