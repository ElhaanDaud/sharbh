# Agent Substrate

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0** (Google / gVisor)
* **Language / Stack:** Cluster runtime (gVisor / microVMs)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Agent Substrate`**

---

## Core Concepts & Technical Mechanisms

High-density agent sandboxing suspending idle agents to storage and resuming in `<500 ms`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cluster runtime (gVisor / microVMs).
* Licensing & supply-chain posture: CNCF Sandbox, **Apache-2.0** (Google / gVisor).
* Verdict rationale: Optional K8s-scale `SandboxProvider` target (`supports_suspend_resume = true`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: High-density agent sandboxing suspending idle agents to storage and resuming in `<500 ms`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional K8s-scale `SandboxProvider` target (`supports_suspend_resume = true`).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Sandbox, **Apache-2.0** (Google / gVisor); Cluster runtime (gVisor / microVMs)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
