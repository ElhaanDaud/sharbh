# SST

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Go
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SST** (`anomalyco/sst`)

---

## Core Concepts & Technical Mechanisms

Full-stack cloud infrastructure-as-code deployment framework.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript / Go.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional external IaC CLI target for cloud deployments.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Full-stack cloud infrastructure-as-code deployment framework.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external IaC CLI target for cloud deployments.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; TypeScript / Go) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
