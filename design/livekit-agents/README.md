# LiveKit Agents

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** Core **Apache-2.0**; **turn-detection weights restricted** (LiveKit Model License: LiveKit Agents framework only)
* **Language / Stack:** Python/Node SDK + SFU
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit Agents**

---

## Core Concepts & Technical Mechanisms

Full-duplex WebRTC voice pipeline with semantic turn detection.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python/Node SDK + SFU.
* Licensing & supply-chain posture: Core **Apache-2.0**; **turn-detection weights restricted** (LiveKit Model License: LiveKit Agents framework only).
* Verdict rationale: Optional remote multi-device WebRTC voice session only; never run restricted turn-detection weights outside LiveKit Agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Full-duplex WebRTC voice pipeline with semantic turn detection.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional remote multi-device WebRTC voice session only; never run restricted turn-detection weights outside LiveKit Agents.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core **Apache-2.0**; **turn-detection weights restricted** (LiveKit Model License: LiveKit Agents framework only); Python/Node SDK + SFU) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
