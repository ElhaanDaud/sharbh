# Isocast

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** macOS Apple Silicon + CLI + MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Isocast** (`anomalyco/isocast`)

---

## Core Concepts & Technical Mechanisms

Open-source OBS alternative recording ISO tracks with low CPU overhead and MCP control.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: macOS Apple Silicon + CLI + MCP.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Optional macOS-only recording/demo CLI/MCP target.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Open-source OBS alternative recording ISO tracks with low CPU overhead and MCP control.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional macOS-only recording/demo CLI/MCP target.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; macOS Apple Silicon + CLI + MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
