# Kitty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **GPL-3.0**
* **Language / Stack:** C, Python, Go
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kitty** (`kovidgoyal/kitty`)

---

## Core Concepts & Technical Mechanisms

Public Kitty graphics protocol, Kitty keyboard protocol, and `kitty @` Unix-socket automation API.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C, Python, Go.
* Licensing & supply-chain posture: Open-source, **GPL-3.0**.
* Verdict rationale: Implement wire compatibility with Kitty's public graphics/keyboard specs clean-room with zero GPL-3.0 code.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Public Kitty graphics protocol, Kitty keyboard protocol, and `kitty @` Unix-socket automation API.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Implement wire compatibility with Kitty's public graphics/keyboard specs clean-room with zero GPL-3.0 code.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **GPL-3.0**; C, Python, Go) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
