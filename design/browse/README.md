# anomalyco/browse

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **MIT**
* **Language / Stack:** MCP server + Chromium extension
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`anomalyco/browse`**

---

## Core Concepts & Technical Mechanisms

Lets agents drive a real user Chromium browser with explicit extension mediation.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: MCP server + Chromium extension.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional external browser MCP runner (ephemeral profile default).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Lets agents drive a real user Chromium browser with explicit extension mediation.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external browser MCP runner (ephemeral profile default).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; MCP server + Chromium extension) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
