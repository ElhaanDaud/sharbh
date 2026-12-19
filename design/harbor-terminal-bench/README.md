# Harbor / Terminal-Bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Apache-2.0 / MIT**
* **Language / Stack:** Python + Docker/sandboxes
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor / Terminal-Bench**

---

## Core Concepts & Technical Mechanisms

Containerized end-to-end coding-agent evaluation suites.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + Docker/sandboxes.
* Licensing & supply-chain posture: **Apache-2.0 / MIT**.
* Verdict rationale: External CI/regression evaluation harness.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Containerized end-to-end coding-agent evaluation suites.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External CI/regression evaluation harness.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0 / MIT**; Python + Docker/sandboxes) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
