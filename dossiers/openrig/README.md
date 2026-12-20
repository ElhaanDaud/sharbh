# OpenRig

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/mvschwarz/openrig` (`9,135` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** (`npm` CLI) driving YAML-defined agent teams inside persistent **`tmux`** sessions
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mvschwarz/openrig` | SPDX `Apache-2.0` | release `v0.8.0` | stars `9,136` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `npm` CLI reads declarative YAML team specs and manages `tmux` sessions. |
| **TUI** | Partial | Uses `tmux` panes and splits as the interactive operator interface. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Declarative YAML team specs:** Defines lead and worker agent topologies in checked-in YAML manifests.
* **Lead-agent coordination:** Uses one designated lead agent to dispatch and supervise sibling CLI agents (`Claude Code`, `Codex`).
* **Persistent `tmux` execution:** Keeps multi-agent teams alive across terminal detachments inside `tmux`.
* **Zero-daemon CLI onboarding:** Ships through `npm` without requiring a dedicated native daemon install.

---

## Architectural Trade-offs and Limitations

* **Fragile `tmux` scraping:** Depends on external `tmux` pane orchestration instead of a typed daemon IPC and PTY shim (`srx-pty`).
* **Node.js and `npm` prerequisite:** Requires Node.js runtime installation and inherits supply-chain risk from `npm` dependencies.
* **No OS sandbox or `Cedar` core:** Worker agents execute inside shared shell environments with ambient secrets and no taint tracking.
* **No multi-surface reach:** Lacks GPU desktop, web, mobile biometric approval, and TV wallboard clients.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenRig Effective Today

* High adoption (`9,135` stars) for simple YAML-defined lead-and-worker topologies.
* Persists running `Claude Code` and `Codex` teams across SSH disconnects via `tmux`.
* Clear, repeatable team definitions that check into version control.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-pty` daemon:** Replaces `tmux` with persistent Unix PTY/ConPTY sessions (`<15 MB` base RSS) and structured `OSC 133`/`7501` status.
* **Fail-closed repo manifests:** Loads `.srx/config.toml` strictly from committed `HEAD` with tighten-only monotonicity so untrusted YAML cannot weaken security.
* **Typed `srx-kernel` team DAG:** Tracks lead/worker `Run`, `Task`, `Dispatch`, and `Mailbox` messages in `STRICT` SQLite tables.
* **Cross-OS six-surface UI:** Runs natively on macOS, Linux, Windows, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling multi-agent lifecycle state to external `tmux` text buffers.
* Letting unverified repository config files grant ambient agent execution permissions.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenRig.

---

## Cross-References

* [tmux-mux Cluster Dossier](../tmux-mux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
