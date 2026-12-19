# Blood

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Systems language compiling to native + WASM
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Blood** (`anomalyco/blood`)

---

## Core Concepts & Technical Mechanisms

Zero `unsafe`, typed algebraic effects, value semantics, content-addressed hashed definitions (Unison-style).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Systems language compiling to native + WASM.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Target language / WASM guest; content-addressed AST definition hashing informs proof-cache keys.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Zero `unsafe`, typed algebraic effects, value semantics, content-addressed hashed definitions (Unison-style).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Target language / WASM guest; content-addressed AST definition hashing informs proof-cache keys.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; Systems language compiling to native + WASM) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
