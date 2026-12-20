# SuperPlane

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [superplanehq/superplane](https://github.com/superplanehq/superplane)
* **Access & License:** Mixed / open-core — **`Apache-2.0`** core plus separate proprietary enterprise license under `/ee/LICENSE` (verified via GitHub `/license` API)
* **Language / Stack:** **Go** control plane and workflow engine plus TypeScript web dashboard coordinating backlog intake, isolated Docker agent runners, SCM, CI checks, and PR review loops
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SuperPlane** (`superplanehq/superplane`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `superplanehq/superplane` | SPDX `NOASSERTION` | release `runner/v0.7.1` | stars `10,606` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SuperPlane (`runner/v0.7.1`) is an open-core Go and TypeScript DevOps/agent workflow engine implementing a "software factory" control plane that turns backlog issues into review-ready pull requests.

* **Backlog-to-PR pipeline:** Connects issue trackers (GitHub Issues), coding agents, source control, CI checks, and human review inside one automated workflow graph.
* **Task intake and scoring:** Listens to incoming backlog items, evaluates readiness, and invokes planning agents before spawning implementation jobs.
* **Isolated Docker agent runners:** Dispatches execution steps to isolated container workers (`runner/v0.7.1`) that author branches, commit edits, and trigger CI pipelines.
* **Approval gates:** Pauses risky stage transitions until operators explicitly approve progression inside the web UI.
* **Automated CI feedback loops:** Routes test failures, lint errors, and review comments back to assigned coding agents until checks turn green.
* **Go orchestration engine:** Executes persistent pipeline state machines inside a compiled self-hostable Go service.
* **Open-core `/ee/` boundary:** Ships core self-hosted automation under `Apache-2.0` while gating enterprise modules inside `/ee/LICENSE`.
* **Declarative node graph:** Models backlog intake, scoring, runner execution, approvals, and CI feedback as typed connected workflow nodes.
* **Branch-safe execution:** Assigns each automated job an isolated branch and Docker runner (`runner/v0.7.1`) before opening a review PR.
* **Status reconciliation:** Polls SCM and CI check suites continuously to trigger targeted remediation runs on regressions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Runner binary (`runner/v0.7.1`) and pipeline setup/configuration commands. |
| TUI | None | No native terminal UI. |
| Desktop GUI | None | No native desktop client. |
| IDE | None | No IDE extension. |
| Web | Full | Primary TypeScript web dashboard for backlog-to-PR graphs, approvals, CI logs, and agent runs. |
| Mobile | None | No native mobile app. |
| Tablet | None | No native tablet app. |
| TV | None | No 10-foot wallboard view. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runner versioning:** Releases separately tag worker runners (for example `runner/v0.7.1`) alongside core server builds.
* **Docker worker isolation:** Runner containers execute coding agents decoupled from the central Go pipeline server.
* **License path boundary:** Repository SPDX reports `NOASSERTION` due to `/ee/LICENSE`; audit every path before referencing any non-core file.
* **Clean-room posture:** Sharbh derives zero source code, prompts, or verbatim schemas from SuperPlane.
* **Event-driven trigger nodes:** Pipeline graphs bind webhook, issue-label, schedule, and PR-review triggers to containerized agent execution steps declaratively.
* **Auditability and replay:** Captures stage transition timestamps, runner logs, and approval decisions per run so teams debug stalled PR workflows step by step.
* **Multi-repo orchestration:** Coordinates cross-repository backlog items and dependent PRs from one central control plane rather than isolated single-repo YAML files.

---

## Architecture

```mermaid
flowchart LR
  Backlog["Issues / Signed Git COBs"] --> Kernel["srx-kernel.db (Single MIT Core, No /ee Split)"]
  Kernel --> DAG["Task DAG + CoW Worktrees + Refinery Queue"]
  DAG --> Verify["srx-verify + srx-oracle (Blind Holdouts)"]
  Verify --> Audit["srx-audit.db (in-toto / DSSE Chain)"]
  Audit --> Surf["6 Surfaces: CLI / TUI / Desktop / Web / Mobile / TV"]
```

* Shipping one unified `MIT` local-first kernel across all six surfaces avoids both `/ee/` enterprise gating and server-only detachment from local terminals.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `10,606` GitHub stars, release `runner/v0.7.1`, pushed `2026-12-20`, SPDX `NOASSERTION` (`superplanehq/superplane`, `Apache-2.0` core + `/ee/LICENSE`).
* **Runtime footprint:** Requires a Go server, web UI, and Docker runner infrastructure — heavier than `<50 MB` idle solo-laptop `srxd`.
* **License hygiene boundary:** Core self-hosted automation uses `Apache-2.0`, while enterprise RBAC, SSO, and compliance modules require `/ee/LICENSE` terms outside Sharbh's `MIT` allowlist.
* **Benchmark note:** Sharbh contains no measured issue-to-PR turnaround comparison between SuperPlane Docker runners and `srx-kernel` CoW worktrees.

---

## Architectural Trade-offs, Security & User Pain Points

* **Open-core `/ee/` split:** Restricts enterprise governance/approval features under a separate license, violating Sharbh's single `MIT` allowlist if copied.
* **Server-first detachment:** Optimizes for remote CI pipelines rather than ultra-low-latency local editor, PTY, and diff workflows.
* **Missing local `Cedar` and blind holdouts:** Lacks per-tool taint policies, `ScopedReverseProxy` secret isolation, and `srx-oracle` hidden holdout separation.
* **Docker runner overhead:** Spawning full container workers per backlog issue adds image-pull and cold-start cost over CoW worktrees.
* **Limited surface reach:** Ships web dashboard only — no native TUI, GPU desktop, biometric mobile approvals, or TV wallboard.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* High adoption (`10,606` stars) automating backlog intake, scoring, Docker execution, CI feedback loops, and approval gates into review-ready PRs.
* Reduces manual glue code between GitHub issues, coding agents, and CI checks.

### How Sharbh Outperforms or Uses This
* **Single `MIT` core (no `/ee/` split):** Ships orchestration, approvals, `ForgeProvider` PR loops, and `Refinery` queues under one permissive `MIT` license.
* **Local-first and offline:** Persists DAG state in `srx-kernel.db` and syncs teams via signed Git COBs and `loro` CRDTs.
* **Cryptographic audit chain:** Records every approval receipt and verification run inside `srx-audit.db` with `in-toto`/`DSSE` export.
* **All six surfaces:** Drives CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV from one kernel.

### Structural Weaknesses Sharbh Refuses to Inherit
* No open-core `/ee/` gating inside core governance, security, or approval paths.
* No web-only control plane detached from local terminal and diff UX.
* Clean-room boundary: zero source code, prompts, or templates copied from SuperPlane.

---

## Primary Sources

* [superplanehq/superplane GitHub repository](https://github.com/superplanehq/superplane)
* [SuperPlane official site](https://superplane.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
