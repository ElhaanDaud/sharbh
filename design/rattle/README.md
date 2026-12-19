# Rattle

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** Open-source, **Apache-2.0** *(folder-specific exceptions)* (Dec 2026 preview)
* **Language / Stack:** Rust-like dependently-typed compiler + AnTT prover (x86-64)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rattle** (`anthropics/rattle` + **AnTT**)

---

## Core Concepts & Technical Mechanisms

Formal `requires`/`ensures` contracts checked down to raw x86-64 bytes; sub-100 ms incremental checks.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust-like dependently-typed compiler + AnTT prover (x86-64).
* Licensing & supply-chain posture: Open-source, **Apache-2.0** *(folder-specific exceptions)* (Dec 2026 preview).
* Verdict rationale: Target language and Tier 0/2 verifier oracle via LSP/CLI (ADE stays in stable Rust).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Formal `requires`/`ensures` contracts checked down to raw x86-64 bytes; sub-100 ms incremental checks.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Target language and Tier 0/2 verifier oracle via LSP/CLI (ADE stays in stable Rust).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0** *(folder-specific exceptions)* (Dec 2026 preview); Rust-like dependently-typed compiler + AnTT prover (x86-64)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
