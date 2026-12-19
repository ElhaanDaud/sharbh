# Strix

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Core **Apache-2.0** + managed cloud
* **Language / Stack:** Python + dynamic containers
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Strix** (`usestrix/strix`)

---

## Core Concepts & Technical Mechanisms

Autonomous pentest agents gating findings on working PoC exploits.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + dynamic containers.
* Licensing & supply-chain posture: Core **Apache-2.0** + managed cloud.
* Verdict rationale: Optional external subprocess inside isolated Tier 1/2 sandboxes emitting SARIF 2.1.0.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Autonomous pentest agents gating findings on working PoC exploits.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external subprocess inside isolated Tier 1/2 sandboxes emitting SARIF 2.1.0.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core **Apache-2.0** + managed cloud; Python + dynamic containers) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
