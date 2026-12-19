# Factory SaaS

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** SaaS *(distinct from Factory Droid CLI)*
* **Language / Stack:** Cloud platform
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Factory SaaS**

---

## Core Concepts & Technical Mechanisms

Managed multi-agent droid platform.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud platform.
* Licensing & supply-chain posture: **Proprietary** SaaS *(distinct from Factory Droid CLI)*.
* Verdict rationale: Clean-room reverse-engineer multi-agent droid workflows natively in `ade-agent-worker` + optional `ade-cluster-bridge`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Managed multi-agent droid platform.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer multi-agent droid workflows natively in `ade-agent-worker` + optional `ade-cluster-bridge`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS *(distinct from Factory Droid CLI)*; Cloud platform).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
