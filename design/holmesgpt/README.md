# HolmesGPT

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Python
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HolmesGPT**

---

## Core Concepts & Technical Mechanisms

Read-only SRE root-cause correlation.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: External CLI/MCP SRE tool.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Read-only SRE root-cause correlation.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External CLI/MCP SRE tool.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Python) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
