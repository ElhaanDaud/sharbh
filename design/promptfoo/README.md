# Promptfoo

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **MIT** *(OpenAI acq. Mar 2026)*
* **Language / Stack:** TS / Node.js CLI (YAML)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Promptfoo**

---

## Core Concepts & Technical Mechanisms

Comparative eval matrices, regressions, prompt-injection red-teaming.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS / Node.js CLI (YAML).
* Licensing & supply-chain posture: **MIT** *(OpenAI acq. Mar 2026)*.
* Verdict rationale: Optional external Node.js CLI (post-acquisition neutrality watch item).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Comparative eval matrices, regressions, prompt-injection red-teaming.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external Node.js CLI (post-acquisition neutrality watch item).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(OpenAI acq. Mar 2026)*; TS / Node.js CLI (YAML)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
