# Archon

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/coleam00/Archon` (`24,161` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** deterministic workflow builder combining agent steps, scripts, validation gates, and Git worktrees
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coleam00/Archon` | SPDX `MIT` | release `v0.20.2` | stars `24,161` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs deterministic workflow definitions and manages isolated worktrees. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native GPU desktop client. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Workflow visibility and approval UX via web components. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Hybrid deterministic graphs:** Mixes probabilistic agent steps with deterministic shell scripts in one workflow definition.
* **Explicit validation gates:** Stops progression between steps until scripted checks pass.
* **Human approval checkpoints:** Pauses workflow branches for explicit operator sign-off before risky actions.
* **Isolated Git worktrees:** Assigns separate worktrees to workflow runs to prevent branch collisions.

---

## Architectural Trade-offs and Limitations

* **TypeScript/Node.js runtime:** Uses higher idle RAM and slower startup than a compiled pure-Rust kernel.
* **Script trust boundary:** Workflow scripts run with broad local permissions without OS-level `Landlock`/`AppContainer` or `Cedar` taint tracking.
* **No blind holdout oracle:** Validation scripts stay visible to the agent inside the worktree rather than running in isolated `srx-oracle` namespaces.
* **Missing multi-surface supervision:** Lacks native TUI, GPU desktop, mobile biometric approval, and TV wallboard surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Archon Effective Today

* Popular (`24,161` stars) pattern pairing deterministic scripts with agent reasoning steps.
* Places explicit validation gates and human approvals between graph nodes.
* Uses isolated Git worktrees for cleaner parallel execution.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Immutable `srx-kernel` DAG:** Executes hybrid deterministic and agent nodes in `STRICT` SQLite state with leases, breakers, and crash recovery.
* **Kernel-enforced approvals:** Signs human approvals as Ed25519 `ApprovalReceipt` records verified by `srxd`, never bypassable by agents.
* **Blind `srx-oracle` checks:** Runs hidden holdout suites in separate mount namespaces so agents cannot game validation gates.
* **Low-RSS multi-surface runtime:** Ships CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV in pure Rust.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js/TypeScript runtime overhead for a core orchestration kernel.
* Agent-visible validation scripts that enable reward hacking.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Archon.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
