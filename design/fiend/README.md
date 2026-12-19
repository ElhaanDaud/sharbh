# Fiend

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Open-source *(verify repo license file)*
* **Language / Stack:** TypeScript / Three.js / Cloudflare / MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fiend** (`anomalyco/fiend`)

---

## Core Concepts & Technical Mechanisms

Live 3D asset workshop with constrained modeling tools and GLB export for agents.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript / Three.js / Cloudflare / MCP.
* Licensing & supply-chain posture: Open-source *(verify repo license file)*.
* Verdict rationale: Optional external 3D asset MCP target.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Live 3D asset workshop with constrained modeling tools and GLB export for agents.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external 3D asset MCP target.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source *(verify repo license file)*; TypeScript / Three.js / Cloudflare / MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
