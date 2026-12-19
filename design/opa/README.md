# OPA

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go / Rego
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`OPA`**

---

## Core Concepts & Technical Mechanisms

Enterprise policy engine composed with Cedar via monotonic deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go / Rego.
* Licensing & supply-chain posture: CNCF Graduated, **Apache-2.0**.
* Verdict rationale: Optional enterprise cluster policy overlay with signed local bundle cache and fail-closed offline mode.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Enterprise policy engine composed with Cedar via monotonic deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional enterprise cluster policy overlay with signed local bundle cache and fail-closed offline mode.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Graduated, **Apache-2.0**; Go / Rego) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
