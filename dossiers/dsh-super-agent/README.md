# dsh-super-agent

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** `https://github.com/vicfei/dsh-super-agent`
* **Access & License:** **MIT**
* **Language / Stack:** **TypeScript** orchestrator with **SQLite** (`better-sqlite3`) single-writer state
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vicfei/dsh-super-agent` | SPDX `MIT` | release `v2.0.1` | stars `35` | pushed `2026-12-09` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs the daemon, admission checks, and CLI worker dispatch loops. |
| **TUI** | None | No interactive terminal dashboard exists. |
| **Desktop GUI** | None | No native desktop workspace exists. |
| **IDE** | None | No editor or LSP client exists. |
| **Web** | None | No native web UI exists; reports go back to issue or chat threads. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Host-enforced admission:** New events pass through immutable host admission tables before any agent runs.
* **Privilege separation:** Untrusted issues, comments, and webhooks cannot alter their own admission rules or scopes.
* **Shadow trust ladder:** Automation advances through three modes: `off`, `observe`, and `auto`.
* **`off` mode:** The orchestrator ignores unrequested inferred tasks and accepts explicit direct commands only.
* **`observe` default:** The host evaluates events and logs "would accept" decisions without repository edits.
* **`auto` mode:** Once operators confirm precision in `observe`, the host allows positive assessments to trigger worker runs.
* **Executor-agnostic workers:** The orchestrator launches external CLI agents inside per-ticket git worktrees with hard timeouts.
* **Transactional state:** SQLite single-writer transactions serialize admission decisions and audit records.

---

## Architectural Trade-offs and Limitations

* **Node.js and native addon risk:** `TypeScript` plus `better-sqlite3` adds runtime overhead and native build complexity.
* **Static table limits:** Simple admission tables lack a formal policy language like `Cedar` for complex principal and resource rules.
* **No OS sandbox layer:** Per-ticket git worktrees isolate branches only. They do not confine host files or network egress.
* **Headless-only UX:** Operators lack live TUI, desktop, web, or mobile views to promote rules from `observe` to `auto`.

---

## How Sharbh Surpasses or Uses This

### What Makes dsh-super-agent Effective Today

* Separates untrusted event text from immutable host-enforced admission tables.
* Uses a practical `off` to `observe` to `auto` trust ladder for safe autonomy rollout.
* Logs shadow decisions before code edits occur, which cuts prompt-injection blast radius.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native Cedar admission engine:** `srx-policy` replaces static SQL tables with immutable, typed `Cedar` admission policies compiled in pure Rust.
* **Built-in trust ladder:** `srx-orchestrate` ships `off`, `observe`, and `auto` modes as first-class primitives, with `observe` as the safe default.
* **Sandboxed worktree workers:** Every admitted ticket launches inside a CoW worktree plus an `srx-sandbox` jail with strict egress rules.
* **Multi-surface audit queue:** Operators inspect shadow "would accept" receipts and promote rules across CLI, TUI, Desktop GUI, Web, Mobile, and Tablet.

### Structural Weaknesses Sharbh Refuses to Inherit

* Worktree-only isolation without kernel filesystem and network sandboxes.
* Runtime dependence on Node.js and native C++ SQLite bindings.
* Headless-only visibility that hides shadow-mode decisions from human reviewers.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
