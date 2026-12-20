# SuperPlane

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/superplanehq/superplane` (`10,605` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Mixed / open-core (**Apache-2.0** core plus separate enterprise license under `/ee/LICENSE`; verified via GitHub `/license` API)
* **Language / Stack:** **Go** control plane coordinating coding agents, SCM, CI, review, approvals, and feedback into PRs
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `superplanehq/superplane` | SPDX `NOASSERTION` | release `runner/v0.7.1` | stars `10,606` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages pipeline configuration and agent runner commands. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native desktop client. |
| **IDE** | None | No IDE extension. |
| **Web** | Full | Primary web dashboard for backlog-to-PR pipelines, approvals, and CI status. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Backlog-to-PR pipeline:** Connects issue trackers, coding agents, source control, CI checks, and human review into one workflow.
* **Approval gates:** Holds automated transitions until operators sign off on risky stages.
* **Feedback loop:** Routes CI failures and review comments back to the assigned coding agent until checks pass.
* **Go orchestration service:** Runs pipeline state machines inside a compiled Go server.

---

## Architectural Trade-offs and Limitations

* **Open-core `/ee` split:** Restricts enterprise modules under a separate `/ee/LICENSE`. Sharbh forbids copying code, prompts, or schemas from non-allowlisted directories.
* **Pipeline-first server:** Focuses on remote CI/backlog coordination instead of a fast local-first editor, PTY, and worktree ADE.
* **No local `Cedar` or blind oracle:** Lacks per-tool taint policies, `ScopedReverseProxy` secret isolation, and isolated hidden holdouts.
* **Missing multi-surface reach:** Lacks native TUI, GPU desktop, mobile biometric approvals, and TV wallboard clients.

---

## How Sharbh Surpasses or Uses This

### What Makes SuperPlane Effective Today

* High adoption (`10,605` stars) for turning backlog issues into review-ready PRs.
* Connects SCM, CI feedback, and approval gates inside one Go service.
* Reduces manual glue between coding agents and pull-request checks.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single `MIT` core:** Ships full orchestration, approvals, `ForgeProvider` PR loops, and `Refinery` queues without an `/ee` license split.
* **Local-first and offline:** Persists DAG state in `srx-kernel.db` and syncs team work over signed Git COBs and `loro` CRDTs.
* **End-to-end cryptographic audit:** Chains every approval receipt and verification run inside `srx-audit.db` with `in-toto`/`DSSE` export.
* **All six surfaces:** Runs CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV from one kernel.

### Structural Weaknesses Sharbh Refuses to Inherit

* Open-core enterprise feature gating inside core governance and approval paths.
* Web-only orchestration detached from local terminal and diff workflows.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from SuperPlane.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
