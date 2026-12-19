# async-openai

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`async-openai`**

---

## Core Concepts & Technical Mechanisms

OpenAI-only HTTP client bindings.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Redundant with `genai` / `opencode-ai` inside `ade-llm-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: OpenAI-only HTTP client bindings.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Redundant with `genai` / `opencode-ai` inside `ade-llm-worker`.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**MIT**; **Rust**).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
