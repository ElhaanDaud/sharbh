# Superpowers

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown skills + hook scripts
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Superpowers (`obra/superpowers`)**

---

## Core Concepts & Technical Mechanisms

Socratic clarification, isolated worktrees, **Red-Green-Refactor TDD**, multi-stage review gates.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Markdown skills + hook scripts.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Back TDD/worktree gates deterministically in `ade-kernel` and Refinery merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Socratic clarification, isolated worktrees, **Red-Green-Refactor TDD**, multi-stage review gates.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Back TDD/worktree gates deterministically in `ade-kernel` and Refinery merge queues.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Markdown skills + hook scripts).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
