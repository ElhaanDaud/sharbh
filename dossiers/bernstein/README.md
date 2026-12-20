# Bernstein

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/sipyourdrink-ltd/bernstein` (`1,224` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** deterministic orchestrator coordinating `40+` CLI agents with zero coordinator LLM tokens
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sipyourdrink-ltd/bernstein` | SPDX `Apache-2.0` | release `v4.1.2` | stars `1,224` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Dispatches `40+` external CLI agents through a deterministic Python loop. |
| **TUI** | None | No interactive terminal dashboard. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Zero-token coordination loop:** Removes any LLM from the orchestration loop so scheduling, gating, and retries cost zero tokens.
* **Test-backed verification:** Runs repository test commands after agent edits before committing.
* **Auto-commit pipeline:** Commits passing agent outputs automatically to advance multi-step work.
* **Broad CLI interop:** Wraps `40+` external coding-agent CLIs behind one dispatch interface.

---

## Architectural Trade-offs and Limitations

* **Python wrapper overhead:** Coordinates external CLIs in Python rather than a `<50 MB` pure-Rust kernel with typed IPC.
* **Blind-oracle gap:** Test verification runs inside the agent-visible workspace rather than an isolated `srx-oracle` namespace.
* **Auto-commit safety risk:** Committing passing changes automatically without `Refinery` merge queues, taint checks, or human `Non-Reversible` gates risks bad history.
* **CLI-only surface:** Lacks native TUI, Desktop GUI, Web, Mobile, Tablet, and TV supervision views.

---

## How Sharbh Surpasses or Uses This

### What Makes Bernstein Effective Today

* Sharp economic insight (`1,224` stars, `Apache-2.0`): deterministic code should orchestrate, costing zero coordinator tokens.
* Supports `40+` coding CLI agents under one simple loop.
* Pairs every dispatch step with deterministic test execution.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero-token Rust kernel (`srx-kernel`):** Schedules `Run`, `Task`, `Dispatch`, breakers, and leases deterministically in pure Rust (`0` LLM tokens for coordination).
* **Hardened `ByoExecutionTier`:** Confines external CLIs inside `srx-sandbox` with `ScopedReverseProxy` secret injection and `ToolGate: OsSandboxOnly` badges.
* **Blind verification + `Refinery`:** Validates outputs in `srx-verify` and `srx-oracle` before staging speculative merges in `Refinery` (`Never auto-push`).
* **Six-surface control:** Supervises every deterministic run from CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spending LLM tokens on deterministic scheduling and retry bookkeeping.
* Auto-committing unreviewed agent edits without `Refinery` and `AssertionBalanceGate` checks.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Bernstein.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
