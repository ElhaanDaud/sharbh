# Daytona

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Archived **Apache-2.0**; v2 server **Proprietary** (Jun 2026); SDKs **Apache-2.0**
* **Language / Stack:** Closed microVM server + SDKs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Daytona**

---

## Core Concepts & Technical Mechanisms

Managed remote AI sandboxes via CLI/SDK.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Closed microVM server + SDKs.
* Licensing & supply-chain posture: Archived **Apache-2.0**; v2 server **Proprietary** (Jun 2026); SDKs **Apache-2.0**.
* Verdict rationale: Optional remote SDK only; archived server excluded.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Managed remote AI sandboxes via CLI/SDK.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional remote SDK only; archived server excluded.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Archived **Apache-2.0**; v2 server **Proprietary** (Jun 2026); SDKs **Apache-2.0**; Closed microVM server + SDKs) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
