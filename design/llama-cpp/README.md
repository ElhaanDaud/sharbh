# llama.cpp

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** C/C++ (Metal, Vulkan, CUDA, CPU)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`llama.cpp` (`llama-server`)**

---

## Core Concepts & Technical Mechanisms

Baseline GGUF runtime, day-zero new architectures, GBNF/`llguidance` grammars.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C/C++ (Metal, Vulkan, CUDA, CPU).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Auto-discovered/supervised localhost OpenAI-compatible HTTP server behind the Resource Lease Broker.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Baseline GGUF runtime, day-zero new architectures, GBNF/`llguidance` grammars.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Auto-discovered/supervised localhost OpenAI-compatible HTTP server behind the Resource Lease Broker.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; C/C++ (Metal, Vulkan, CUDA, CPU)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
