# Graphite

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Proprietary** (Cursor acq.)
* **Language / Stack:** Cloud SaaS + CLI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Graphite**

---

## Core Concepts & Technical Mechanisms

Stacked branch and PR queue management.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud SaaS + CLI.
* Licensing & supply-chain posture: **Proprietary** (Cursor acq.).
* Verdict rationale: Clean-room reverse-engineer stacked branch workflows natively atop `jj` `ChangeId` and Refinery (zero proprietary lock-in).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Stacked branch and PR queue management.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer stacked branch workflows natively atop `jj` `ChangeId` and Refinery (zero proprietary lock-in).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** (Cursor acq.); Cloud SaaS + CLI).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
