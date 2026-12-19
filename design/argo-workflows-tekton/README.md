# Argo Workflows / Tekton

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go / Kubernetes CRDs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Argo Workflows` / `Tekton`**

---

## Core Concepts & Technical Mechanisms

K8s-native DAG engines bursting overnight Software Factory, Digital Twin, and fuzzing suites.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go / Kubernetes CRDs.
* Licensing & supply-chain posture: CNCF Graduated, **Apache-2.0**.
* Verdict rationale: Optional `WorkflowRunner` burst targets via `ade-cluster-bridge` (dedicated `ade-oracle` namespace/bucket).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: K8s-native DAG engines bursting overnight Software Factory, Digital Twin, and fuzzing suites.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional `WorkflowRunner` burst targets via `ade-cluster-bridge` (dedicated `ade-oracle` namespace/bucket).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Graduated, **Apache-2.0**; Go / Kubernetes CRDs) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
