# OpenChamber

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/openchamber/openchamber` (`https://openchamber.dev`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Electron**, **React**, **Node.js**, **Capacitor** mobile wrapper, **VS Code** extension, built over the **OpenCode** SDK (HTTP/WebSocket)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openchamber/openchamber` | SPDX `MIT` | release `v2.11.0` | stars `13,881` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages local server startup and configuration; delegates agent execution to OpenCode. |
| **TUI** | None | No native terminal UI; relies on OpenCode for terminal sessions. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app with built-in Browser Panel and visual page annotations. |
| **IDE** | Extension (VS Code) | Official VS Code and Open VSX extension with sidebar chat, selections, and diff views. |
| **Web** | Full | Browser/PWA client connects to the local OpenChamber server over HTTP and WebSocket. |
| **Mobile** | Companion (Capacitor) | Mobile builds wrap the React web interface via Capacitor for remote access. |
| **Tablet** | Partial | Responsive web and Capacitor views adapt to larger screens; no bespoke tablet panes. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **OpenCode SDK client layer:** OpenChamber acts as a graphical control plane over one or more OpenCode backend servers via HTTP and WebSocket.
* **Session Goals:** Users define a finish criterion per session. The server checks progress after each turn until completion, block, or token limit.
* **Multi-Run and Fusion:** Multi-Run sends one prompt to up to five models in isolated sessions or Git worktrees. Fusion combines the best edits into one branch.
* **Guided Diffs (Changes Walkthrough):** Groups large diffs into logical steps in reading order and explains how each edit connects.
* **Browser visual annotations:** Desktop Browser Panel lets users click elements, select regions, or sketch overlays to send visual context to an agent.
* **UI password and passkeys:** `OPENCHAMBER_UI_PASSWORD` gates remote access. Registered passkeys (Face ID, Touch ID, hardware keys) authenticate follow-up sessions.

---

## Architectural Trade-offs and Limitations

* **Heavy Electron and Node.js stack:** Electron, React, Node.js, and Capacitor consume high idle RAM and depend on Chromium updates.
* **Single-engine dependency:** Core workflows depend on the OpenCode SDK instead of an engine-agnostic pure-Rust daemon and ACP protocol core.
* **Desktop-only browser annotations:** Visual element overlays work only in the Electron desktop app, not in VS Code or web clients.
* **Password-gated HTTP model:** Browser protection starts from a shared UI password rather than default E2E-encrypted P2P device identity.
* **No sandbox or blind proof core:** Lacks OS-level disposable worker isolation, default-deny `Cedar` policies, and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenChamber Effective Today

* Adds thoughtful supervision UX such as Session Goals, Multi-Run model comparison, Fusion merges, and Guided Diffs walkthroughs.
* Pairs a desktop Browser Panel with click-and-sketch visual annotations for frontend edits.
* Ships broad client reach across Electron, web/PWA, Capacitor mobile, and VS Code with passkey login.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Low-RSS pure-Rust stack:** `srxd` (`<15 MB` base RSS) and `srx-ui` replace Electron, Node.js, and Capacitor with one native binary and `wasm32` web build.
* **Engine-agnostic Task DAG:** `srx-kernel` drives native multi-model fan-out, structured merge gates, and goal budgets across any ACP-compatible or local model.
* **Six-surface guided diffs:** `srx-vcs` produces `ChangeId` stacked diffs and ordered walkthrough tours on Desktop, TUI, Web, Mobile, Tablet, and TV.
* **Zero-password P2P identity:** `srx-net` authenticates devices with passkeys and `iroh` E2E encryption by default, with `Cedar` policies on every tool call.

### Structural Weaknesses Sharbh Refuses to Inherit

* High memory footprint from bundled Electron, Chromium, Node.js, and Capacitor wrappers.
* Product state and orchestration bound strictly to the OpenCode SDK.
* Key visual annotation workflows locked inside one desktop wrapper instead of shared IR.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenChamber.

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
