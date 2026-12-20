# CodeNomad

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/NeuralNomadsAI/CodeNomad` (2,712 stars)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Pure **Rust** backend (`codenomad-rs`), **Rune** GPU UI (`codenomad-rune`), **WebAssembly** web client, native **iOS and Android** apps, for **OpenCode**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NeuralNomadsAI/CodeNomad` | SPDX `MIT` | release `v2.0.3` | stars `2,712` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Starts the `codenomad-rs` daemon and pairs remote clients; relies on OpenCode backend. |
| **TUI** | None | Relies on OpenCode for terminal UI; no native Rune TUI client. |
| **Desktop GUI** | Native (Rust/Rune) | Cross-platform desktop app for macOS, Windows, and Linux with no Electron or Node.js. |
| **IDE** | Partial | Provides split diffs, history search, and sandboxed panel extensions, not a full LSP IDE. |
| **Web** | Full (`wasm32`) | Compiles the Rust/Rune interface to WebAssembly for browser sessions. |
| **Mobile** | Native | iOS and Android remote clients connect to `codenomad-rs` over HTTPS or `OpenTunnel`. |
| **Tablet** | Partial | Mobile apps scale to tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust rewrite:** Version 2 replaces Electron and Node.js with `codenomad-rs` and GPU-accelerated `codenomad-rune`. RAM stays under 50 to 90 MB.
* **Single-codebase targets:** One Rust codebase renders Desktop, WebAssembly browser clients, and native iOS and Android apps.
* **Missions and task graphs:** Supports recursive sub-missions, task dependencies, event triggers, and playbooks (`delivery`, `debug`, `wayfinder`).
* **Git worktree mobility:** Creates Git worktrees, moves active AI sessions with sub-sessions across worktrees, and shows split diffs and commit history.
* **Remote pairing (`OpenTunnel`):** Reaches remote `codenomad-rs` daemons over direct HTTPS or `OpenTunnel` relay pairing with zero inbound firewall ports.
* **Transcript controls:** Filters tool calls and thoughts live, searches full history, hosts sandboxed panel extensions, and previews mobile web viewports.

---

## Architectural Trade-offs and Limitations

* **Single-engine lock-in:** Deeply targets the OpenCode backend service instead of an engine-agnostic pure-Rust daemon with local `mistral.rs` and ACP support.
* **Missing TUI and TV surfaces:** SSH-only operators and wallboard monitors have no first-class interface.
* **Custom `Rune` UI dependency:** Presentation state ties to `codenomad-rune` instead of trait-separated renderers for terminal, GPU, and `wasm32` views.
* **Relay-based remote pairing:** `OpenTunnel` adds a relay dependency compared with direct NAT-traversed `iroh` QUIC peer paths.
* **No formal proof or `Cedar` core:** Playbooks and sandboxed UI panels lack default-deny `Cedar` capability policies and blind `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes CodeNomad Effective Today

* Proves that a Rust and GPU UI replacement for Electron cuts idle RAM below 90 MB and speeds up long transcript scroll.
* Ships Desktop, `wasm32` Web, and native mobile apps from one Rust codebase with zero Node.js overhead.
* Adds structured missions, recursive task graphs, session-to-worktree moves, and live transcript filters.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Engine-agnostic `srxd` core:** Sharbh runs native local models (`mistral.rs`), ACP providers, and tools inside one `<15 MB` base-RSS daemon with zero OpenCode lock-in.
* **Full six-surface parity:** `srx-ui` covers CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV from one typed state model.
* **Direct `iroh` P2P and `loro` CRDT:** `srx-net` and `srx-store` deliver NAT-traversed E2E sync and offline CRDT collaboration without a mandatory tunnel relay.
* **Complete trust and proof stack:** `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` policies, OS sandboxes, and blind `srx-oracle` proofs surpass playbook wrappers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Tight product dependency on a single external coding agent service (OpenCode).
* No SSH TUI or TV surface inside a single-codebase Rust architecture.
* Relay-first remote access without native CRDT offline sync and blind oracle gates.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from CodeNomad.

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
