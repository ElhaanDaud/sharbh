# Zoekt

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go daemon
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zoekt**

---

## Core Concepts & Technical Mechanisms

Trigram regex search across massive multi-repo trees.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go daemon.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional external daemon for very large multi-repo enterprise mirrors.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Trigram regex search across massive multi-repo trees.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external daemon for very large multi-repo enterprise mirrors.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Go daemon) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
