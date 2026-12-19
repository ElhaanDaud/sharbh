# llguidance

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **MIT** *(incl. `derivre`)*
* **Language / Stack:** **Rust** core (C/C++/Py FFI)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`llguidance`** (`guidance-ai/llguidance`)

---

## Core Concepts & Technical Mechanisms

Earley CFG + derivative regex lexer computing token masks in ~50 us CPU for 128k vocab; used in `llama.cpp`, vLLM, SGLang.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** core (C/C++/Py FFI).
* Licensing & supply-chain posture: **MIT** *(incl. `derivre`)*.
* Verdict rationale: Default pure-Rust grammar-constrained decoder inside `ade-llm-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Earley CFG + derivative regex lexer computing token masks in ~50 us CPU for 128k vocab; used in `llama.cpp`, vLLM, SGLang.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default pure-Rust grammar-constrained decoder inside `ade-llm-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** core (C/C++/Py FFI)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
