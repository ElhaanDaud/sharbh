# kagent

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Go / Kubernetes CRDs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kagent`**

---

## Core Concepts & Technical Mechanisms

GitOps AgentOps CRDs for agents, prompts, and tools.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go / Kubernetes CRDs.
* Licensing & supply-chain posture: CNCF Sandbox, **Apache-2.0**.
* Verdict rationale: One-way export target compiled from `.ade/` + Git (never bidirectional authority).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: GitOps AgentOps CRDs for agents, prompts, and tools.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** One-way export target compiled from `.ade/` + Git (never bidirectional authority).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Sandbox, **Apache-2.0**; Go / Kubernetes CRDs) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
