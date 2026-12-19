# LiveKit SFU Server

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit SFU Server**

---

## Core Concepts & Technical Mechanisms

Multi-party WebRTC Selective Forwarding Unit server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go binary.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Out-of-process self-hosted or remote SFU binary for multi-party A/V rooms.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Multi-party WebRTC Selective Forwarding Unit server.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process self-hosted or remote SFU binary for multi-party A/V rooms.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Go binary) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
