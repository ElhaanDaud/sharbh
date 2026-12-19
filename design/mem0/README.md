# Mem0

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Python / TS
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mem0**

---

## Core Concepts & Technical Mechanisms

Fact extraction and user-memory indexing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python / TS.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Opt-in external MCP server only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Fact extraction and user-memory indexing.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Opt-in external MCP server only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Python / TS) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
