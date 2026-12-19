# Ollama

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** **MIT**
* **Language / Stack:** Go daemon + `llama.cpp`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ollama**

---

## Core Concepts & Technical Mechanisms

Model registry/pull and HTTP serving.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go daemon + `llama.cpp`.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Auto-discovered optional localhost OpenAI-compatible HTTP endpoint.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Model registry/pull and HTTP serving.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Auto-discovered optional localhost OpenAI-compatible HTTP endpoint.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; Go daemon + `llama.cpp`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
