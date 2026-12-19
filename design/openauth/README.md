# OpenAuth

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Hono
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenAuth** (`anomalyco/openauth`)

---

## Core Concepts & Technical Mechanisms

Self-hosted standards-based OAuth/OIDC provider.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript / Hono.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional external self-hosted SSO provider for team/cluster deployments.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Self-hosted standards-based OAuth/OIDC provider.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external self-hosted SSO provider for team/cluster deployments.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; TypeScript / Hono) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
