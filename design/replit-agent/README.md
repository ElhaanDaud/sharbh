# Replit Agent

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** SaaS
* **Language / Stack:** Cloud containers + managed DB
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Replit Agent**

---

## Core Concepts & Technical Mechanisms

Holistic file + chat + memory + DB checkpoints.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud containers + managed DB.
* Licensing & supply-chain posture: **Proprietary** SaaS.
* Verdict rationale: Clean-room reverse-engineer holistic file+chat+memory+DB rollback natively via Sharbh's two-phase `HolisticCheckpoint` manifest.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Holistic file + chat + memory + DB checkpoints.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer holistic file+chat+memory+DB rollback natively via Sharbh's two-phase `HolisticCheckpoint` manifest.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS; Cloud containers + managed DB).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
