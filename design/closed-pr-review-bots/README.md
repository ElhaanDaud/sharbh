# Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** SaaS
* **Language / Stack:** Cloud code-graph/AST/PR bots
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito**

---

## Core Concepts & Technical Mechanisms

Cross-file PR impact, concurrency bug detection, IDE fix hand-off.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud code-graph/AST/PR bots.
* Licensing & supply-chain posture: **Proprietary** SaaS.
* Verdict rationale: Clean-room reverse-engineer cross-file graph PR impact analysis, concurrency checks, and one-click finding-to-fix UX natively in `ade-sf-worker` + `ade-index-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Cross-file PR impact, concurrency bug detection, IDE fix hand-off.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer cross-file graph PR impact analysis, concurrency checks, and one-click finding-to-fix UX natively in `ade-sf-worker` + `ade-index-worker`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS; Cloud code-graph/AST/PR bots).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
