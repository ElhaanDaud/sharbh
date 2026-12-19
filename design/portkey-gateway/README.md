# Portkey Gateway

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **MIT** core (+ commercial cloud plane)
* **Language / Stack:** TS (Node/Bun/Workers, ~120 KB)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Portkey Gateway** (`Portkey-AI/gateway`)

---

## Core Concepts & Technical Mechanisms

Retries, fallbacks, weighted load balancing, circuit breaking, semantic caching, guardrails.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS (Node/Bun/Workers, ~120 KB).
* Licensing & supply-chain posture: **MIT** core (+ commercial cloud plane).
* Verdict rationale: Optional external MIT proxy; core routing/circuit-breaking lives natively in Rust `ade-llm-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Retries, fallbacks, weighted load balancing, circuit breaking, semantic caching, guardrails.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external MIT proxy; core routing/circuit-breaking lives natively in Rust `ade-llm-worker`.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** core (+ commercial cloud plane); TS (Node/Bun/Workers, ~120 KB)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
