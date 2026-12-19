# adk-rust

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **Apache-2.0** *(optional vision codec uses SAM License)*
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`adk-rust`**

---

## Core Concepts & Technical Mechanisms

Typed workflow graph patterns.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **Apache-2.0** *(optional vision codec uses SAM License)*.
* Verdict rationale: Typed Task DAG IR built natively in `ade-kernel` excluding non-Apache codecs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Typed workflow graph patterns.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Typed Task DAG IR built natively in `ade-kernel` excluding non-Apache codecs.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Apache-2.0** *(optional vision codec uses SAM License)*; **Rust**).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
