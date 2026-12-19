# Figma Code Connect

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MIT**
* **Language / Stack:** TypeScript CLI (`.figma.ts` templates)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma Code Connect** (`@figma/code-connect`)

---

## Core Concepts & Technical Mechanisms

Maps design components to React/SwiftUI/Compose/HTML code.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript CLI (`.figma.ts` templates).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional external CLI interop for Figma design systems.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Maps design components to React/SwiftUI/Compose/HTML code.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external CLI interop for Figma design systems.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; TypeScript CLI (`.figma.ts` templates)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
