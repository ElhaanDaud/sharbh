# Mergify

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **Proprietary** core (closed since 2022)
* **Language / Stack:** Cloud SaaS
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Mergify**

---

## Core Concepts & Technical Mechanisms

Speculative parallel merge queues and batch bisection.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud SaaS.
* Licensing & supply-chain posture: **Proprietary** core (closed since 2022).
* Verdict rationale: Clean-room build speculative/sequential verification queues natively inside Sharbh's Refinery (`ade-vcs` + `ade-kernel`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Speculative parallel merge queues and batch bisection.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room build speculative/sequential verification queues natively inside Sharbh's Refinery (`ade-vcs` + `ade-kernel`).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** core (closed since 2022); Cloud SaaS).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
