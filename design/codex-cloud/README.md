# Codex Cloud

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** cloud service
* **Language / Stack:** Managed Linux containers
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Codex Cloud**

---

## Core Concepts & Technical Mechanisms

Default-off outbound network and vault secret injection.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Managed Linux containers.
* Licensing & supply-chain posture: **Proprietary** cloud service.
* Verdict rationale: Optional remote PR bridge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Default-off outbound network and vault secret injection.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional remote PR bridge.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** cloud service; Managed Linux containers) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
