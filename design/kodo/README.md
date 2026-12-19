# Kodo

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python CLI orchestrator wrapping external coding agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kodo** (`ikamensh/kodo`)

---

## Core Concepts & Technical Mechanisms

Overnight orchestration splitting goals into sequential/parallel Git-worktree stages with low-cost orchestrator + worker CLIs + independent Architect/Tester agents.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python CLI orchestrator wrapping external coding agents.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Implement staged overnight worktree DAGs and independent verifier agents natively inside `ade-kernel` without Python.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Overnight orchestration splitting goals into sequential/parallel Git-worktree stages with low-cost orchestrator + worker CLIs + independent Architect/Tester agents.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement staged overnight worktree DAGs and independent verifier agents natively inside `ade-kernel` without Python.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Python CLI orchestrator wrapping external coding agents).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
