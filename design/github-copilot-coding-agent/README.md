# GitHub Copilot Coding Agent

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** **Proprietary** cloud service
* **Language / Stack:** GitHub Actions runners
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot Coding Agent**

---

## Core Concepts & Technical Mechanisms

Ephemeral CI-hosted PR task execution.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: GitHub Actions runners.
* Licensing & supply-chain posture: **Proprietary** cloud service.
* Verdict rationale: Optional remote PR bridge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Ephemeral CI-hosted PR task execution.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional remote PR bridge.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** cloud service; GitHub Actions runners) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
