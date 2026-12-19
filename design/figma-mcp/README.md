# Figma MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **Proprietary**
* **Language / Stack:** HTTP JSON-RPC MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma MCP**

---

## Core Concepts & Technical Mechanisms

Design tokens, layout trees, component context (no native Linux desktop app).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: HTTP JSON-RPC MCP.
* Licensing & supply-chain posture: **Proprietary**.
* Verdict rationale: Optional HTTP MCP interop for Figma seat holders.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Design tokens, layout trees, component context (no native Linux desktop app).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional HTTP MCP interop for Figma seat holders.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary**; HTTP JSON-RPC MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
