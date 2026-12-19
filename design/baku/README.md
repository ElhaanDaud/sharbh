# Baku

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Open-source, **`GPL-3.0-or-later`**
* **Language / Stack:** **Rust** headless Blender daemon + Psychoscript JS + CLI + MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Baku** (`anomalyco/baku`)

---

## Core Concepts & Technical Mechanisms

Agent-controlled 3D scene manipulation with atomic rollbacks via Psychoscript instead of Python.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** headless Blender daemon + Psychoscript JS + CLI + MCP.
* Licensing & supply-chain posture: Open-source, **`GPL-3.0-or-later`**.
* Verdict rationale: Out-of-process CLI/MCP target only — never link `GPL-3.0-or-later` code into Sharbh.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Agent-controlled 3D scene manipulation with atomic rollbacks via Psychoscript instead of Python.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process CLI/MCP target only — never link `GPL-3.0-or-later` code into Sharbh.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **`GPL-3.0-or-later`**; **Rust** headless Blender daemon + Psychoscript JS + CLI + MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
