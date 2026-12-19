# Anthropic Computer Use / OpenAI CUA

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Proprietary**
* **Language / Stack:** Cloud APIs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Anthropic Computer Use / OpenAI CUA**

---

## Core Concepts & Technical Mechanisms

Vendor-locked computer-use loops.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud APIs.
* Licensing & supply-chain posture: **Proprietary**.
* Verdict rationale: Clean-room reverse-engineer desktop/GUI actuation using local `AccessKit`/accessibility-tree diffs and OS-sandboxed runners (zero vendor lock-in).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Vendor-locked computer-use loops.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer desktop/GUI actuation using local `AccessKit`/accessibility-tree diffs and OS-sandboxed runners (zero vendor lock-in).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary**; Cloud APIs).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
