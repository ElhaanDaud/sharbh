# Sculptor

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/imbue-ai/sculptor` (`imbue-ai/sculptor`, `https://imbue.com`)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Electron** (**TypeScript** / **React** frontend) and **Python** backend (~56.7% of repository)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `imbue-ai/sculptor` | SPDX `MIT` | release `sculptor-v0.50.0` | stars `289` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop workspace only; no standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal interface. |
| **Desktop GUI** | Native (Electron) | Electron app for macOS (Apple Silicon) and Linux. |
| **IDE** | Partial | Embedded terminal, diff view, and Pairing Mode sync into external IDEs. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Parallel isolated workspaces:** Sculptor maps each agent task to an isolated Git worktree or optional Docker dev container. Agents run tests and edit files without collisions.
* **Cached dev containers:** Pre-cached Docker images shorten boot time. They skip repeated `pip install` or `npm install` runs.
* **Streaming harness control:** Sculptor attaches to `Claude Code` and `Pi` as structured streaming processes rather than blind PTYs. It exposes context meters, plans, and tool calls.
* **Session recovery:** Structured control logs let Sculptor restore active agent state after desktop crashes.
* **Pairing Mode:** Operators sync live edits from an agent workspace into a local IDE for direct review and takeover.

---

## Architectural Trade-offs and Limitations

* **Heavy Electron and Python stack:** Electron plus a Python backend increases idle RAM and startup latency compared to a native Rust daemon.
* **Docker dependency for hard isolation:** Worktrees alone do not enforce OS syscall boundaries. Hard isolation requires Docker daemon setup and container disk overhead.
* **Platform gaps:** Builds target macOS Apple Silicon and Linux only. Sculptor omits Windows, SSH TUI, Web, Mobile, Tablet, and TV.
* **Wrapper architecture:** Sculptor orchestrates external agent harnesses (`Claude Code`, `Pi`) instead of a native Rust agent core.
* **No formal verification gate:** Sculptor omits `Cedar` tool policies, `ChangeId` stacked diffs, blinded `srx-oracle` checks, and P2P collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes Sculptor Effective Today

* Combines cached dev-container isolation with fast Git worktree workflows inside one desktop view.
* Uses structured harness streams instead of fragile terminal scraping for plan views and crash recovery.
* Offers Pairing Mode to inspect or take over live agent work inside a familiar editor.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Low-RSS native Rust runtime:** `srxd` and `srx-pty` keep idle memory below 15 MB without Electron or Python runtimes.
* **Zero-Docker default isolation:** Sharbh enforces Seatbelt, Landlock, `seccompiler`, and `WASI 0.3` sandboxes natively before optional micro-VM escalation.
* **Built-in editor and diff review:** `srx-ui` pairs `ropey` edits and `ChangeId` stacked diffs with agent streams. No IDE sync bridge is needed.
* **All-surface continuity:** Users control live sessions from CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron memory footprint paired with a multi-process Python orchestration backend.
* Optional Docker dependency for process isolation where host OS sandboxes suffice.
* Desktop-only reach with zero Windows, SSH TUI, Web, Mobile, Tablet, or TV support.

---

## Cross-References

* [Container Use Dossier](../container-use/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Pi Dossier](../pi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
