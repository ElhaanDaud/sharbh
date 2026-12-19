# Devin

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** SaaS
* **Language / Stack:** Cloud microVMs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Devin**

---

## Core Concepts & Technical Mechanisms

Block-diff snapshots and autonomous task runner.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud microVMs.
* Licensing & supply-chain posture: **Proprietary** SaaS.
* Verdict rationale: Clean-room reverse-engineer block-diff review snapshots and autonomous session UX natively over Rust `ade-kernel` + Tier 1/2 sandboxes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Block-diff snapshots and autonomous task runner.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer block-diff review snapshots and autonomous session UX natively over Rust `ade-kernel` + Tier 1/2 sandboxes.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS; Cloud microVMs).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
