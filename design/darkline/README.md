# Darkline

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (Rune UI) + CLI + MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Darkline** (`anomalyco/darkline`)

---

## Core Concepts & Technical Mechanisms

Native cross-platform PDF reader/editor with programmatic agent CLI and MCP server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Rune UI) + CLI + MCP.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Optional external PDF CLI/MCP tool (zero coupling to core).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Native cross-platform PDF reader/editor with programmatic agent CLI and MCP server.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external PDF CLI/MCP tool (zero coupling to core).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; **Rust** (Rune UI) + CLI + MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
