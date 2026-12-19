# nats-server

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go server binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`nats-server`**

---

## Core Concepts & Technical Mechanisms

Distributed messaging and JetStream server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go server binary.
* Licensing & supply-chain posture: CNCF Graduated, **Apache-2.0**.
* Verdict rationale: External team/cluster server only (not required on solo laptops).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Distributed messaging and JetStream server.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External team/cluster server only (not required on solo laptops).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Graduated, **Apache-2.0**; Go server binary) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
