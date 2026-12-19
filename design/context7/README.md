# Context7

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Client **MIT**; hosted backend **Proprietary**
* **Language / Stack:** TS MCP + SaaS
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Context7**

---

## Core Concepts & Technical Mechanisms

Versioned library documentation MCP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS MCP + SaaS.
* Licensing & supply-chain posture: Client **MIT**; hosted backend **Proprietary**.
* Verdict rationale: Opt-in external MCP server only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Versioned library documentation MCP.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Opt-in external MCP server only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Client **MIT**; hosted backend **Proprietary**; TS MCP + SaaS) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
