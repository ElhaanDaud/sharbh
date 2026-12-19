# Expo MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MIT** *(hosted service quota-limited)*
* **Language / Stack:** TS/Bun, `@expo/mcp-tunnel`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Expo MCP** (`expo/expo-mcp`)

---

## Core Concepts & Technical Mechanisms

Docs, deps, simulator control (iOS macOS-only), EAS logs, RN DevTools over MCP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/Bun, `@expo/mcp-tunnel`.
* Licensing & supply-chain posture: **MIT** *(hosted service quota-limited)*.
* Verdict rationale: Optional external MCP target without bundling Bun.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Docs, deps, simulator control (iOS macOS-only), EAS logs, RN DevTools over MCP.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external MCP target without bundling Bun.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(hosted service quota-limited)*; TS/Bun, `@expo/mcp-tunnel`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
