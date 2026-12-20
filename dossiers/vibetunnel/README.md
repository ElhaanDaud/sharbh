# VibeTunnel

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/amantus-ai/vibetunnel` (`brew install --cask vibetunnel`, `npm install -g vibetunnel`, `https://vibetunnel.sh`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Native **macOS** menu-bar app (Apple Silicon) with **Node.js** server and **web browser** terminal proxy (`vt` CLI wrapper)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `amantus-ai/vibetunnel` | SPDX `MIT` | release `v1.0.0-beta.18` | stars `4,710` | pushed `2026-08-05` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Provides the `vt` wrapper to forward local shell sessions into the web proxy. |
| **TUI** | None | No standalone terminal multiplexer or SSH TUI client. |
| **Desktop GUI** | Native (macOS menu bar) | Control center for Apple Silicon Macs; Intel and headless Linux hosts use the `npm` package. |
| **IDE** | None | No integrated code editor, AST index, or LSP client. |
| **Web** | Full | Streams local PTY output and keyboard input into desktop or mobile web browsers. |
| **Mobile** | Web-only | Mobile browsers control sessions; no native iOS or Android app. |
| **Tablet** | Web-only | Relies on responsive browser pages; no native tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Zero-config shell proxy:** Users run `vt` inside a local shell. The wrapper keeps existing aliases, environment variables, and active processes intact.
* **Browser terminal proxy:** A local server exposes active PTY streams over HTTP and WebSocket to any browser client.
* **Remote tunnel hooks:** Users pair VibeTunnel with Tailscale or ngrok to reach local macOS sessions from outside the LAN.
* **Agent status indicators:** The web UI detects active AI CLI tools and shows live runtime and status badges.
* **Menu-bar control center:** On Apple Silicon Macs, a tray app manages server state and installs `/usr/local/bin/vt`.

---

## Architectural Trade-offs and Limitations

* **Node.js runtime dependency:** Headless hosts and Intel Macs depend on Node.js 22 to 24 packages, which add RSS overhead and dependency churn.
* **macOS-first desktop UX:** Native menu-bar management targets Apple Silicon only. Linux and Windows lack native desktop integration.
* **External network exposure:** Remote reach depends on third-party tunnels such as Tailscale or ngrok rather than built-in end-to-end encrypted P2P transport.
* **Terminal proxy only:** VibeTunnel lacks CoW worktrees, Task DAG orchestration, integrated diffs, `Cedar` policy gates, and code-editor panes.
* **Unbounded blast radius:** Exposed browser sessions relay raw shell input with no fine-grained capability policy or blind verification layer.

---

## How Sharbh Surpasses or Uses This

### What Makes VibeTunnel Effective Today

* Exposes an existing local shell to a browser with one short `vt` command.
* Keeps local aliases, environment variables, and active agent processes without a separate remote environment.
* Fits quick mobile checks of macOS agent runs via Tailscale or ngrok.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single pure-Rust runtime:** `srxd` and `srx-pty` replace the Node.js proxy and macOS tray app with one `<15 MB` base-RSS binary on macOS, Linux, and Windows.
* **Built-in E2E P2P transport:** `srx-net` connects Web (`wasm32`), Mobile, Tablet, and TV clients over `iroh` QUIC relays with zero third-party tunnel setup.
* **Unified ADE surface:** Remote browsers inspect structured Task DAG status, `ChangeId` stacked diffs, approvals, and live terminals inside one workspace.
* **Fail-closed authorization:** Every remote action passes capability-scoped `Cedar` checks and passkey authentication by default.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js runtime requirements for headless terminal proxy sessions.
* External tunnel dependencies to secure remote shell access.
* Raw unrestricted PTY proxies with no diff view, worktree control, or policy enforcement.
* Clean-room boundary: Sharbh copies zero source code, assets, or templates from VibeTunnel.

---

## Cross-References

* [Canario Dossier](../canario/README.md)
* [cmux Dossier](../cmux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
