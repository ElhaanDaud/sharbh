# Unsloth

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** Core (`unsloth/*`, `tests/*`, `scripts/*`) **Apache-2.0**; **Studio/UI/`unsloth_cli` `AGPL-3.0`**
* **Language / Stack:** Python / PyTorch / Triton / CUDA
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unsloth** (`unslothai/unsloth`)

---

## Core Concepts & Technical Mechanisms

Low-VRAM LoRA/QLoRA/SFT/GRPO trace-to-adapter fine-tuning & GGUF export.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python / PyTorch / Triton / CUDA.
* Licensing & supply-chain posture: Core (`unsloth/*`, `tests/*`, `scripts/*`) **Apache-2.0**; **Studio/UI/`unsloth_cli` `AGPL-3.0`**.
* Verdict rationale: Offline external Python subprocess invoking **Apache-2.0 core entrypoint allowlist only** — block Studio/UI/`unsloth_cli` at startup.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Low-VRAM LoRA/QLoRA/SFT/GRPO trace-to-adapter fine-tuning & GGUF export.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Offline external Python subprocess invoking **Apache-2.0 core entrypoint allowlist only** — block Studio/UI/`unsloth_cli` at startup.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core (`unsloth/*`, `tests/*`, `scripts/*`) **Apache-2.0**; **Studio/UI/`unsloth_cli` `AGPL-3.0`**; Python / PyTorch / Triton / CUDA) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
