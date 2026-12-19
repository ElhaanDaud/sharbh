# outlines

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Python + Rust
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`outlines` (`outlines-core`)**

---

## Core Concepts & Technical Mechanisms

Upfront FSM compilation with slower dynamic-schema TTFT.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + Rust.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Superseded by lazy-compiling pure-Rust `llguidance`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: Upfront FSM compilation with slower dynamic-schema TTFT.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Superseded by lazy-compiling pure-Rust `llguidance`.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**Apache-2.0**; Python + Rust).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
