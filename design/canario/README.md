# Canario

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://rioterm.com/canario` (`canarioterm`, Homebrew `brew install --cask canario`; spun off from `raphamorim/rio`)
* **Access & License:** **Proprietary / Closed-Source** (free macOS binary; closed in August 2026 due to maintainer burnout and AI-generated issue/PR spam)
* **Language / Stack:** Native **macOS AppKit / Metal** frontend built over **Rust** `librio` / `rio-vt` core (`sugarloaf` lineage)
* **Sharbh Verdict:** **Supersede**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Inherits Rio execution flags (`-e`/`--command`, `-w`/`--working-dir`) plus confirmation-gated `canario://` deep links. |
| **TUI** | None | No SSH or headless terminal interface. |
| **Desktop GUI** | Native (macOS only) | Requires macOS 14 Sonoma or later on Apple Silicon. No Intel macOS, Linux, or Windows build. |
| **IDE** | None | Terminal workspace only; no integrated code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Spaces and split layouts:** Canario groups tabs and resizable splits inside color-coded Spaces. It restores layouts, working directories, and scrollback after app restart.
* **Live tab previews:** Pointer hover on a sidebar tab shows a live terminal preview. Users monitor builds and agents without context switches.
* **Picture-in-Picture pane:** Users pop any pane into an always-on-top pop-out window. One click docks the pane back into its original tab.
* **Quick Terminal and command palette:** A global shortcut summons a drop-down terminal overlay. `Cmd+K` opens a fuzzy command palette for panes and actions.
* **Image peek and OCR:** Inline image support covers Sixel, iTerm2 (`OSC 1337`), and Kitty graphics. Live Text extracts chart text and clickable QR codes. Users drag images straight into Finder, Slack, or Figma.
* **Punycode link safety:** Pointer hover on a URL shows a safety card with resolved ASCII hostnames. `Shift+Cmd+U` launches keyboard link hints to prevent lookalike phishing.
* **AI agent attention tracking:** Canario tracks `Claude Code`, `Codex`, and `OpenCode` sessions. Dock and menu-bar alerts fire when an agent requests input.
* **Deep-link automation:** `canario://quick` and `canario://new?space=Work&cwd=~/api` integrate with Raycast and Shortcuts. Command execution always requires explicit user confirmation.
* **Telemetry posture:** The author states Canario collects zero telemetry. Network calls occur only for update checks.

---

## Architectural Trade-offs and Limitations

* **Closed-source binary:** Source closure in August 2026 blocks independent audits, security patches, and supply-chain verification. Historical snapshots remain inside `raphamorim/rio` Git history only.
* **macOS Apple Silicon lock-in:** Native AppKit excludes Linux, Windows, Intel macOS, SSH TUI, Web, Mobile, Tablet, and TV.
* **Window-bound PTY lifetime:** App exit or a crash terminates live child processes. Scrollback restoration does not replace a crash-isolated multiplexer daemon.
* **Terminal-only scope:** Canario lacks an integrated `ropey` editor, `ChangeId` stacked diffs, CoW worktrees, `Cedar` sandbox enforcement, blind `srx-oracle` proofs, and P2P collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes Canario Effective Today

* Combines browser-style Spaces, live hover tab previews, Picture-in-Picture panes, and a summonable Quick Terminal in a fast native app.
* Adds practical safety touches such as punycode link-safety hover cards, keyboard link hints, and confirmation-gated `canario://` deep links.
* Surfaces inline image peek, text extraction, drag-out export, and AI agent attention indicators cleanly.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Open `MIT` pure-Rust stack across six surfaces:** Sharbh ships auditable `MIT` Rust code on macOS, Linux, Windows, Web, Mobile, Tablet, and TV.
* **Crash-isolated PTY persistence:** `srx-pty` (`<15 MB` base RSS) keeps live shells and agents alive across UI crashes, upgrades, and `srxd` restarts.
* **Unified ADE workflow:** `srx-ui` merges terminals with `srx-editor`, `ChangeId` stacked diffs, CoW worktrees, `Cedar` sandboxes, `srx-oracle`, and zero-SaaS collaboration.
* **Clean-room terminal crafts:** Sharbh adds punycode link-safety hover cards (`Cmd+Shift+U` hints), PiP pop-out panes (`srx pane float`), and live SHM hover previews. It also adds inline Kitty `t=d`/`OSC 1337` image peek and confirmation-gated `sharbh://` links.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary closed-source distribution that prevents auditability and third-party patches.
* macOS Apple Silicon lock-in with zero Linux, Windows, SSH, Web, Mobile, Tablet, or TV coverage.
* App-bound PTY lifetimes that kill active agent processes on crash or update.
* Clean-room boundary: Sharbh copies zero proprietary source code, assets, or binaries from Canario.

---

## Cross-References

* [Rio Dossier](../rio/README.md)
* [cmux Dossier](../cmux/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
