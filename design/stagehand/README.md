# Stagehand

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **MIT**
* **Language / Stack:** TypeScript
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stagehand**

---

## Core Concepts & Technical Mechanisms

`act`/`extract`/`observe` browser action caching.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional external MCP/sidecar QA runner.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: `act`/`extract`/`observe` browser action caching.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external MCP/sidecar QA runner.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; TypeScript) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
