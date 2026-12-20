# Kaku

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/tw93/Kaku` (`https://kaku.fun`, Homebrew `brew install --cask kaku`)
* **Access & License:** Open-source, **MIT** (customized WezTerm fork; `6,315` GitHub stars verified December 2026)
* **Language / Stack:** **Rust** (WezTerm core + Metal GPU) + embedded **Lua** (`kaku.lua`) + zsh shell kit
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tw93/Kaku` | SPDX `MIT` | stars `6,315` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kaku`, `kaku ai`, `kaku chat`, `kaku remote`, `kaku init`, `kaku doctor`, and `kaku cli` pane automation. |
| **TUI** | Partial | Bundles optional `Yazi` and `Lazygit` inside PTY panes; no standalone SSH TUI. |
| **Desktop GUI** | Native (macOS only) | Metal-accelerated WezTerm fork for macOS; no Linux or Windows build. |
| **IDE** | None | Terminal workspace only; no integrated code editor or LSP client. |
| **Web** | Partial | `kaku remote` streams local terminal sessions into a browser link. |
| **Mobile** | None | README points to a separate app named `Clam` (`clam.day`). |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Zero-config WezTerm preset:** Kaku bundles JetBrains Mono, automatic light and dark theme sync, zsh completion, and syntax highlighting. It keeps compatibility with `kaku.lua` user scripts.
* **Native splits and restore:** Users open tabs and splits (`Cmd+D`), restore sessions and working directories, and open a right-click pane menu. Wrapped URLs stay clickable with `Cmd+Click`.
* **Optional tool shortcuts:** Kaku launches `Yazi` (`Cmd+Shift+Y`) and `Lazygit` (`Cmd+Shift+G`) inside terminal panes for fast file and Git actions.
* **Agent status indicators:** The top-right bar shows active agent status and fires Claude Code attention alerts. An AI Tools Config helper covers Claude Code, Codex, Gemini CLI, Copilot CLI, and Kimi Code.
* **Built-in LLM assistant:** `kaku ai` reads `assistant.toml` for BYO LLM keys. `Cmd+Shift+E` suggests fixes for failed commands, and `# <description>` translates text into shell commands.
* **Shared chat store:** `Cmd+L` and `kaku chat` share one local conversation history across panes.
* **Remote attach and scripting:** `kaku remote` shares local sessions over a browser link. `kaku init`, `kaku doctor`, and `kaku cli` support diagnostics and pane handoffs.
* **Sibling ecosystem:** The README cites sibling tools `tw93/Waza`, `tw93/Kami`, and `Clam`.

---

## Architectural Trade-offs and Limitations

* **macOS-only lock-in:** Native macOS packaging excludes Linux, Windows, SSH TUI, Mobile, Tablet, and TV users.
* **App-bound PTY lifetime:** The WezTerm window process owns child shells. Kaku lacks a crash-isolated `<15 MB` daemon that survives UI restarts.
* **Embedded Lua runtime:** Lua script configuration (`kaku.lua`) widens the attack surface and drifts from declarative project configs.
* **External wrapper scope:** Wrapping `Yazi`, `Lazygit`, and vendor CLIs leaves Kaku without `srx-editor`, `ChangeId` stacked diffs, CoW worktrees, `Cedar` sandboxes, `srx-oracle` proofs, or P2P collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes Kaku Effective Today

* Gives macOS developers a fast, zero-config WezTerm fork with JetBrains Mono, theme sync, splits, and session restore.
* Integrates practical prompt-level AI helpers (`Cmd+Shift+E`, `#` translation, `kaku chat`) and agent attention alerts directly inside the terminal.
* Simplifies setup with `kaku init`, `kaku doctor`, `kaku cli`, and optional `Yazi`/`Lazygit` shortcuts.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Six-surface pure-Rust parity:** Sharbh ships `MIT` Rust binaries for macOS, Linux, Windows, SSH TUI (`Ratatui`), Web, Mobile, Tablet, and TV.
* **Crash-isolated PTY daemon:** `srx-pty` (`<15 MB` base RSS) keeps live shells and agents alive across UI crashes and upgrades. It supports `OSC 133`, `OSC 7501`, `OSC 7577`, and `INV-SURF-24` Punycode/`OSC 8` link safety.
* **Declarative zero-config defaults:** Sharbh configures workspaces with `.srx/config.toml` and sensible defaults. It needs zero embedded Lua runtime.
* **End-to-end encrypted remote attach:** `srx share --qr` connects Web and Mobile clients over `iroh` QUIC E2EE instead of plain browser relay links.
* **Unified ADE workflow:** `srx-ui` combines terminals with `srx-editor`, CoW worktrees, `Cedar` confinement, `srx-agent`, and blind `srx-oracle` checks.

### Structural Weaknesses Sharbh Refuses to Inherit

* macOS-only binary distribution without Linux, Windows, SSH TUI, Mobile, Tablet, or TV support.
* Embedded Lua scripting runtime beside declarative configuration files.
* Window-bound PTY lifetimes that terminate live agents on exit or crash.
* Unconfined external CLI wrappers without `Cedar` policy or `INV-SURF-24` link guards.
* Clean-room boundary: Sharbh copies zero source code, assets, or prompts from Kaku.

---

## Cross-References

* [WezTerm Dossier](../wezterm/README.md)
* [Canario Dossier](../canario/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [VibeTunnel Dossier](../vibetunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
