# Orchestrator.inc

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/orchestratorinc/agent-orchestrator` (`https://orchestrator.inc`, 16,025 stars, 5 curated lists)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** desktop workspace (macOS, Windows, Linux), **Git worktrees**, **Kanban** dashboard, **iPhone and Android** companion apps (QR pair)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OrchestratorInc/agent-orchestrator` | SPDX `Apache-2.0` | release `v0.16.2` | stars `16,028` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Drives 35+ external CLI agents and harnesses as isolated worker processes. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI client. |
| **Desktop GUI** | Native (TypeScript shell) | Cross-platform desktop workspace for macOS, Windows, and Linux with live Kanban lanes. |
| **IDE** | None | Focuses on fleet orchestration, PR tracking, and diffs rather than a full code editor. |
| **Web** | None | Relies on desktop and mobile companion apps instead of a standalone web ADE. |
| **Mobile** | Companion | iPhone and Android apps pair by QR code for CI status, chat steer, and approvals. |
| **Tablet** | Partial | Companion mobile app adapts to tablets; no dedicated multi-pane tablet UI. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Coordinator and worker fleet:** A primary project agent splits high-level goals into worker tasks executed in parallel.
* **Worktree isolation per worker:** Each worker receives its own Git branch and worktree to avoid concurrent file edits on one checkout.
* **Live Kanban PR board:** Worker cards move automatically across lanes that reflect progress, pull request state, CI status, and code review.
* **Automated CI feedback loop:** Failed CI checks, review comments, and merge conflicts route back to the responsible worker branch until merge.
* **Broad agent catalog:** Supports 35+ coding CLIs and harnesses, such as Claude Code, Codex, and OpenHands.
* **QR-paired mobile approvals:** Mobile apps let users inspect CI checks, chat with workers, and approve commands away from the desk.

---

## Architectural Trade-offs and Limitations

* **TypeScript fleet runtime overhead:** Multiple worker shells, PR pollers, and UI views in TypeScript add high memory pressure and JS dependency churn.
* **Unbounded external CLI trust:** Orchestrates 35+ external CLIs without a unified OS sandbox, default-deny `Cedar` policy engine, or signed capability tokens.
* **Git-only CI polling model:** Routing failures back into the same worker loop risks token burn when root causes lie in shared specs or flaky tests.
* **Missing TUI, Web, and IDE core:** Users leave the app to edit code directly or manage headless SSH hosts.
* **No formal verification gate:** CI feedback relies on repo tests alone, without blind `srx-oracle` proofs, property checks, or SARIF policy enforcement.

---

## How Sharbh Surpasses or Uses This

### What Makes Orchestrator.inc Effective Today

* Validates end-to-end fleet supervision from task breakdown to parallel worktrees, PR status, CI feedback, and merge.
* Connects a live Kanban board across desktop and QR-paired iOS and Android apps for approvals on the go.
* Supports wide interoperability across 35+ external agent CLIs under an `Apache-2.0` license.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Typed Task DAG kernel:** `srx-kernel` replaces prompt-only worker dispatch with structured Task DAG IR, explicit budgets, retry caps, and lease locks.
* **Sub-15 MB Rust core:** `srxd` and `srx-vcs` run instant CoW worktrees and `ChangeId` stacked diffs across all six surfaces, plus TUI and Web (`wasm32`).
* **Blind CI and oracle gates:** `srx-oracle` isolates independent test and proof checks so workers cannot game CI or burn tokens on loops.
* **E2E P2P device pairing:** `srx-net` pairs phones, tablets, and TV dashboards over `iroh` QUIC with passkeys and `Cedar` approval policies.

### Structural Weaknesses Sharbh Refuses to Inherit

* High-RSS TypeScript supervision stacks tied to unmanaged third-party CLI processes.
* Retry loops that feed raw CI logs back into workers with no budget or root-cause circuit breaker.
* Desktop-plus-mobile scope that omits SSH TUI, Web (`wasm32`), and in-process code editing.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Orchestrator.inc.

---

## Cross-References

* [Orca Dossier](../orca/README.md)
* [OpenHands Dossier](../openhands/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
