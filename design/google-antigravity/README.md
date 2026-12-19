# Google Antigravity

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary**
* **Language / Stack:** Electron `Code - OSS` fork + cloud
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Google Antigravity**

---

## Core Concepts & Technical Mechanisms

Agent Manager, browser actuation, artifact review.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Electron `Code - OSS` fork + cloud.
* Licensing & supply-chain posture: **Proprietary**.
* Verdict rationale: Clean-room reverse-engineer Agent Manager, browser QA loop, and structured artifact review natively in pure Rust over open MCP/WASI standards.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Agent Manager, browser actuation, artifact review.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer Agent Manager, browser QA loop, and structured artifact review natively in pure Rust over open MCP/WASI standards.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary**; Electron `Code - OSS` fork + cloud).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
