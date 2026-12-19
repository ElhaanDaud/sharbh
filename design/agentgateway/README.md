# agentgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** Linux Foundation / AAIF, **Apache-2.0**
* **Language / Stack:** Standalone **Rust** proxy binary (NOT on `crates.io`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`agentgateway`**

---

## Core Concepts & Technical Mechanisms

Data-plane proxy for MCP and A2A traffic with PII masking, RBAC tool authz, and OTel emission (also embedded inside `kgateway` v2.1+).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Standalone **Rust** proxy binary (NOT on `crates.io`).
* Licensing & supply-chain posture: Linux Foundation / AAIF, **Apache-2.0**.
* Verdict rationale: Out-of-process Rust proxy sidecar for external/remote HTTP MCP & A2A egress (single `AgentPolicyGate` hop; never double-proxy with `rmcp`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Data-plane proxy for MCP and A2A traffic with PII masking, RBAC tool authz, and OTel emission (also embedded inside `kgateway` v2.1+).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process Rust proxy sidecar for external/remote HTTP MCP & A2A egress (single `AgentPolicyGate` hop; never double-proxy with `rmcp`).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Linux Foundation / AAIF, **Apache-2.0**; Standalone **Rust** proxy binary (NOT on `crates.io`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
