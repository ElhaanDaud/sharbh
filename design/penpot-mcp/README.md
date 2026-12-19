# Penpot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MPL-2.0**
* **Language / Stack:** TS MCP + WebSocket
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Penpot MCP**

---

## Core Concepts & Technical Mechanisms

Self-hosted browser vector canvas mutation.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS MCP + WebSocket.
* Licensing & supply-chain posture: **MPL-2.0**.
* Verdict rationale: Optional external local MCP endpoint (zero MPL-2.0 code in core).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Self-hosted browser vector canvas mutation.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external local MCP endpoint (zero MPL-2.0 code in core).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MPL-2.0**; TS MCP + WebSocket) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
