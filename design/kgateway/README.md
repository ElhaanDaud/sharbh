# kgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Envoy + Gateway API (embeds `agentgateway` v2.1+)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kgateway`**

---

## Core Concepts & Technical Mechanisms

Cluster-boundary LLM/MCP routing, RBAC, and egress control.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Envoy + Gateway API (embeds `agentgateway` v2.1+).
* Licensing & supply-chain posture: CNCF Sandbox, **Apache-2.0**.
* Verdict rationale: Optional cluster-boundary proxy (marks `ade.policy_applied=true` to prevent double masking/counting).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Cluster-boundary LLM/MCP routing, RBAC, and egress control.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional cluster-boundary proxy (marks `ade.policy_applied=true` to prevent double masking/counting).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Sandbox, **Apache-2.0**; Envoy + Gateway API (embeds `agentgateway` v2.1+)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
