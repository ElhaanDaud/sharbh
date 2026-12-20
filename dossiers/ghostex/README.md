# Ghostex

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/maddada/ghostex`
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust**, **GPUI** GPU-accelerated UI, **`libghostty` / `libghostty-vt`** native terminal core, companion mobile apps over **Tailscale**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `maddada/Ghostex` | SPDX `MIT` | release `v13.8.0` | stars `1,908` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches and coordinates CLI agents inside native workspace panes. |
| **TUI** | None | No SSH or headless terminal-based multiplexer UI. |
| **Desktop GUI** | Native | Rust and GPUI workspace built around macOS first, with Linux and Windows targets. |
| **IDE** | None | Focuses on agent chats and terminal panes rather than a full code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | Companion | iOS and Android companion apps connect to persistent host sessions over Tailscale. |
| **Tablet** | Partial | Companion mobile app can scale to tablets; no dedicated multi-pane tablet shell. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Rust and GPUI workspace:** Avoids Electron by pairing Rust state management with Zed `gpui` GPU rendering for fast frame times.
* **Embedded `libghostty` core:** Uses `libghostty` / `libghostty-vt` to provide native GPU terminal surfaces inside the GPUI window tree.
* **Unified agent hub:** Groups parallel chats and CLI tools such as Claude Code and Codex in one macOS-centered workspace.
* **Persistent host sessions:** Long-lived agent processes stay alive on the host computer while UI windows attach or disconnect.
* **Tailscale mobile bridge:** Companion iOS and Android apps reach local desktop sessions across a Tailscale tailnet without public ports.

---

## Architectural Trade-offs and Limitations

* **Zig FFI build complexity:** Embedded `libghostty` introduces cross-language Zig/C FFI toolchains, platform packaging friction, and macOS-first assumptions.
* **External mesh dependency:** Mobile remote access relies on users who install and maintain Tailscale separately.
* **No integrated IDE core:** Lacks an embedded `ropey` editor, Tree-sitter/SCIP graph, `ChangeId` stacked diffs, and full CoW worktree lifecycle.
* **Missing TUI, Web, and TV surfaces:** Headless SSH workflows and browser clients have no first-class UI.
* **No policy or proof plane:** Agent sessions lack default-deny `Cedar` capability policies, disposable worker sandboxes, and blind `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes Ghostex Effective Today

* Replaces Electron with a low-memory Rust and GPUI desktop shell.
* Reuses high-speed Ghostty terminal emulation directly inside a multi-agent workspace.
* Adds iOS and Android companion reach to persistent host sessions.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero Zig/C FFI in core:** Sharbh uses pure-Rust `alacritty_terminal` behind a first-party trait. This keeps `cargo build` simple across all targets.
* **Built-in E2E P2P networking:** `srx-net` connects Desktop, Web (`wasm32`), Mobile, Tablet, and TV via `iroh` QUIC relays with zero Tailscale setup.
* **Unified ADE workflow:** `srx-ui` combines persistent `srx-pty` panes with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, and Task DAG IR.
* **Default-deny security:** `Cedar` policies, OS sandboxes, and blind `srx-oracle` verification govern every agent run.

### Structural Weaknesses Sharbh Refuses to Inherit

* Cross-language `libghostty` FFI dependencies and macOS-first desktop skew.
* External VPN requirements for basic phone-to-desktop session control.
* Agent workspaces without code editing, stacked diffs, or capability sandboxes.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Ghostex.

---

## Cross-References

* [Ghostty Dossier](../ghostty/README.md)
* [Zed Dossier](../zed/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
