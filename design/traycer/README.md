# Traycer

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Core desktop **MIT**; sync/inference **Proprietary**
* **Language / Stack:** TS / Electron
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Traycer** (`traycerai/traycer`)

---

## Core Concepts & Technical Mechanisms

BYOA parallel worktree desktop with spec/plan/verify loops.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS / Electron.
* Licensing & supply-chain posture: Core desktop **MIT**; sync/inference **Proprietary**.
* Verdict rationale: Native Rust spec-verify worktree UX without Electron.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: BYOA parallel worktree desktop with spec/plan/verify loops.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Native Rust spec-verify worktree UX without Electron.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Core desktop **MIT**; sync/inference **Proprietary**; TS / Electron).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
