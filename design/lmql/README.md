# LMQL

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python/SQL-superset query lang
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LMQL** (`eth-sri/lmql`)

---

## Core Concepts & Technical Mechanisms

Token-level constraint-guided decoding combining control flow and logit masks.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python/SQL-superset query lang.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Constraint-guided decoding implemented natively via MIT Rust `llguidance` (Section 15) with zero Python.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Token-level constraint-guided decoding combining control flow and logit masks.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Constraint-guided decoding implemented natively via MIT Rust `llguidance` (Section 15) with zero Python.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; Python/SQL-superset query lang).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
