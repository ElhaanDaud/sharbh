# Exo

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** v1.0+ **Apache-2.0** *(older `ex-exo` GPL-3.0)*
* **Language / Stack:** Python + Rust + Swift + Apple MLX
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Exo** (`exo-explore/exo`)

---

## Core Concepts & Technical Mechanisms

P2P LAN discovery & pipeline/tensor sharding across Apple Silicon Macs (RDMA over Thunderbolt; Linux CUDA experimental).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + Rust + Swift + Apple MLX.
* Licensing & supply-chain posture: v1.0+ **Apache-2.0** *(older `ex-exo` GPL-3.0)*.
* Verdict rationale: Optional Apple Silicon LAN backend behind a circuit-broken `LlmTransport` with explicit failover tier warning.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: P2P LAN discovery & pipeline/tensor sharding across Apple Silicon Macs (RDMA over Thunderbolt; Linux CUDA experimental).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional Apple Silicon LAN backend behind a circuit-broken `LlmTransport` with explicit failover tier warning.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (v1.0+ **Apache-2.0** *(older `ex-exo` GPL-3.0)*; Python + Rust + Swift + Apple MLX) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
