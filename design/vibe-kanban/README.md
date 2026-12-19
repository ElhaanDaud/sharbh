# Vibe Kanban

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust (Tokio, Axum, `git2`, SQLite + filesystem logs) + React/TS
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Vibe Kanban** (`BloopAI/vibe-kanban`)

---

## Core Concepts & Technical Mechanisms

Kanban dispatch across 10+ CLI agents in worktrees; offloads append-only agent logs to flat disk files; live diff comments.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust (Tokio, Axum, `git2`, SQLite + filesystem logs) + React/TS.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Unify worktree Kanban, checksummed flat-disk log spilling, and inline diff comments natively without hardcoded executors or React web UI.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Kanban dispatch across 10+ CLI agents in worktrees; offloads append-only agent logs to flat disk files; live diff comments.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Unify worktree Kanban, checksummed flat-disk log spilling, and inline diff comments natively without hardcoded executors or React web UI.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; Rust (Tokio, Axum, `git2`, SQLite + filesystem logs) + React/TS).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
