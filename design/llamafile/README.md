# Llamafile

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **Apache-2.0** (`llama.cpp`/`whisper.cpp` deltas **MIT**)
* **Language / Stack:** C/C++ / Cosmopolitan APE
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Llamafile** (`Mozilla-Ocho/llamafile`)

---

## Core Concepts & Technical Mechanisms

Bundles engine + GGUF into one portable executable.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C/C++ / Cosmopolitan APE.
* Licensing & supply-chain posture: **Apache-2.0** (`llama.cpp`/`whisper.cpp` deltas **MIT**).
* Verdict rationale: Optional export target for packaging fine-tuned models.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Bundles engine + GGUF into one portable executable.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional export target for packaging fine-tuned models.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0** (`llama.cpp`/`whisper.cpp` deltas **MIT**); C/C++ / Cosmopolitan APE) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
