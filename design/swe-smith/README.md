# SWE-smith

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **MIT**
* **Language / Stack:** Python + Docker
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SWE-smith**

---

## Core Concepts & Technical Mechanisms

Synthetic bug-fix evaluation task generator (52k+ tasks).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + Docker.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: External CI evaluation generator.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Synthetic bug-fix evaluation task generator (52k+ tasks).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External CI evaluation generator.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; Python + Docker) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
