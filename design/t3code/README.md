# T3 Code

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/pingdotgg/t3code` (`https://t3.codes`, `brew install --cask t3-code`, `npx t3@latest`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript**, **Node.js** WebSocket server (`t3`), **Electron** desktop, **Web** UI, **iOS and Android** apps, **Git worktrees**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pingdotgg/t3code` | SPDX `MIT` | release `v0.1.17` | stars `106,052` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `t3` CLI starts the local WebSocket server and hosts the web client. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI client. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app for macOS, Windows, and Linux. |
| **IDE** | None | Diff viewer and PR actions only; no integrated code editor or LSP client. |
| **Web** | Full | Browser interface syncs identical threads against the host `t3` server. |
| **Mobile** | Native | iOS and Android apps connect over LAN, Tailscale, or T3 Connect. |
| **Tablet** | Partial | Mobile apps operate on tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Multi-agent control surface:** Wraps Claude Code, Codex, Cursor, Grok Build, and OpenCode inside one thread hub. Users switch models mid-thread.
* **Single-server live sync:** One Node.js WebSocket server (`t3`) syncs identical live threads across Desktop, Web, iOS, and Android clients.
* **BYO-subscription posture:** Reuses local logins and plans for wrapped agents rather than billing a new platform subscription.
* **Per-thread Git worktrees:** Each thread optionally runs inside an isolated Git worktree with inline diffs, commit controls, push, and one-button PR creation.
* **Usage and quota telemetry:** Tracks token history, estimated API-equivalent cost, cache hit rates, and quota limits across connected tools.
* **Remote link options:** Reaches host servers over local LAN, Tailscale, or the optional T3 Connect bridge.

---

## Architectural Trade-offs and Limitations

* **Electron and Node.js footprint:** Bundled Chromium and a Node.js server incur high base memory cost and slow cold starts on developer laptops.
* **Thin wrapper over vendor CLIs:** Core execution relies on external agent logins and CLI output formats that break when vendor flags shift.
* **Optional hosted relay (`T3 Connect`):** Convenience remote access nudges users toward a hosted bridge instead of pure zero-SaaS P2P networking.
* **No TUI, IDE, or TV surface:** SSH-only work and direct code editing force users back into external editors and shells.
* **No sandbox or proof core:** Lacks default-deny `Cedar` capability policies, disposable worker isolation, and blind `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes T3 Code Effective Today

* Unifies five popular agent CLIs (Claude Code, Codex, Cursor, Grok Build, OpenCode) with mid-thread model swaps.
* Keeps Desktop, Web, iOS, and Android synchronized to one host server with clean usage and quota metrics.
* Pairs per-thread Git worktrees with inline diffs and fast commit/PR buttons.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Sub-15 MB pure-Rust daemon:** `srxd` replaces Electron and Node.js across CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV.
* **Zero-SaaS P2P networking:** `srx-net` uses `iroh` QUIC relays and passkeys. It removes external Tailscale setup and hosted connect bridges.
* **Typed usage and budget gates:** `srx-kernel` tracks token costs, cache hits, and quota caps as hard Task DAG budgets, not passive charts.
* **Full ADE and safety core:** `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `Cedar` sandboxes, and `srx-oracle` replace thin CLI wrappers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron and Node.js runtime stacks for a multi-agent control hub.
* Fragile screen-scrape wrappers around proprietary agent CLIs that change frequently.
* Hosted remote-connect bridges as the default alternative to true P2P mesh links.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from T3 Code.

---

## Cross-References

* [Claude Code Dossier](../claude-code/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
