# Unity AI / Unity MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Official CLI **Proprietary**; `CoplayDev` **MIT**; `IvanMurzak` **Apache-2.0**
* **Language / Stack:** C# / Python `FastMCP` / ASP.NET SignalR
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Unity AI / Unity MCP**

---

## Core Concepts & Technical Mechanisms

Live scene hierarchy, asset mutation, console logs, test runs inside Unity Editor (Linux supported).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C# / Python `FastMCP` / ASP.NET SignalR.
* Licensing & supply-chain posture: Official CLI **Proprietary**; `CoplayDev` **MIT**; `IvanMurzak` **Apache-2.0**.
* Verdict rationale: External MCP target for running Unity Editors.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Live scene hierarchy, asset mutation, console logs, test runs inside Unity Editor (Linux supported).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External MCP target for running Unity Editors.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Official CLI **Proprietary**; `CoplayDev` **MIT**; `IvanMurzak` **Apache-2.0**; C# / Python `FastMCP` / ASP.NET SignalR) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
