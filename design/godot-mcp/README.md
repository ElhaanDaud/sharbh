# Godot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Godot **MIT** *(Jun 2026 policy: core PRs no AI)*; `Coding-Solo` **MIT**; `IvanMurzak` **Apache-2.0**
* **Language / Stack:** Node/TS CLI + GDScript or C#/.NET
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Godot MCP**

---

## Core Concepts & Technical Mechanisms

Scene/node creation, headless runs, debug capture, RQL queries on macOS/Linux.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Node/TS CLI + GDScript or C#/.NET.
* Licensing & supply-chain posture: Godot **MIT** *(Jun 2026 policy: core PRs no AI)*; `Coding-Solo` **MIT**; `IvanMurzak` **Apache-2.0**.
* Verdict rationale: Optional external stdio MCP target (zero Node/.NET bundled).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Scene/node creation, headless runs, debug capture, RQL queries on macOS/Linux.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external stdio MCP target (zero Node/.NET bundled).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Godot **MIT** *(Jun 2026 policy: core PRs no AI)*; `Coding-Solo` **MIT**; `IvanMurzak` **Apache-2.0**; Node/TS CLI + GDScript or C#/.NET) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
