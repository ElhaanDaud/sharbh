# LM Studio

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** **Proprietary** (free workplace)
* **Language / Stack:** Closed GUI + `llama.cpp`/MLX
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LM Studio**

---

## Core Concepts & Technical Mechanisms

Desktop model manager and local HTTP server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Closed GUI + `llama.cpp`/MLX.
* Licensing & supply-chain posture: **Proprietary** (free workplace).
* Verdict rationale: Auto-discovered optional localhost OpenAI-compatible HTTP endpoint.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Desktop model manager and local HTTP server.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Auto-discovered optional localhost OpenAI-compatible HTTP endpoint.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** (free workplace); Closed GUI + `llama.cpp`/MLX) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
