# TRL

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Python / PyTorch
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TRL**

---

## Core Concepts & Technical Mechanisms

Transformer Reinforcement Learning trainer for SFT/DPO/GRPO.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python / PyTorch.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional offline Linux GPU post-training worker.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Transformer Reinforcement Learning trainer for SFT/DPO/GRPO.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional offline Linux GPU post-training worker.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Python / PyTorch) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
