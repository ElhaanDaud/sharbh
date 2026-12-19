# Rig

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rig**

---

## Core Concepts & Technical Mechanisms

Provider and vector-store trait abstractions.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Reference trait ergonomics inside single `LlmTransport` without duplicate SDK layers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Provider and vector-store trait abstractions.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Reference trait ergonomics inside single `LlmTransport` without duplicate SDK layers.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**MIT**; **Rust**).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
