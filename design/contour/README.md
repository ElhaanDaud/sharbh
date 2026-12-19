# Contour

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** C++ (OpenGL/Qt)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Contour** (`contour-terminal/contour`)

---

## Core Concepts & Technical Mechanisms

Semantic command blocks with foldable output and gutter exit-status marks; persistent detach/reattach sessions.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++ (OpenGL/Qt).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Implement foldable semantic command blocks and gutter status marks in pure Rust without C++/Qt.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Semantic command blocks with foldable output and gutter exit-status marks; persistent detach/reattach sessions.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement foldable semantic command blocks and gutter status marks in pure Rust without C++/Qt.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; C++ (OpenGL/Qt)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
