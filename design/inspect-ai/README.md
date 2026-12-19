# Inspect AI (UK AISI)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **MIT**
* **Language / Stack:** Python 3.11+ (`uv`), CLI (`inspect eval`/`view`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Inspect AI** (UK AISI)

---

## Core Concepts & Technical Mechanisms

Multi-turn sandboxed agent eval harness with MCP tools and 200+ tasks.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python 3.11+ (`uv`), CLI (`inspect eval`/`view`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional external Python CI eval runner targeting local zero-egress endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Multi-turn sandboxed agent eval harness with MCP tools and 200+ tasks.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external Python CI eval runner targeting local zero-egress endpoints.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; Python 3.11+ (`uv`), CLI (`inspect eval`/`view`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
