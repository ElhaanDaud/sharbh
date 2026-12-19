# Kiro

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** (AWS)
* **Language / Stack:** Electron `Code - OSS` fork + cloud
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kiro**

---

## Core Concepts & Technical Mechanisms

EARS spec DAGs, steering docs, hooks.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Electron `Code - OSS` fork + cloud.
* Licensing & supply-chain posture: **Proprietary** (AWS).
* Verdict rationale: Clean-room reverse-engineer EARS spec DAGs, steering files, and lifecycle hooks natively inside `.ade/` + Task DAG IR.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: EARS spec DAGs, steering docs, hooks.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer EARS spec DAGs, steering files, and lifecycle hooks natively inside `.ade/` + Task DAG IR.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** (AWS); Electron `Code - OSS` fork + cloud).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
