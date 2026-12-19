# Lean 4 (+ Pantograph / LeanDojo-v2)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** Lean 4 & Pantograph **Apache-2.0**; LeanDojo-v2 **MIT**
* **Language / Stack:** Lean 4 + small C++ TCB kernel; LSP/REPL
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Lean 4 (+ Pantograph / LeanDojo-v2)**

---

## Core Concepts & Technical Mechanisms

Dependent-type proofs checked by small kernel rejecting hallucinated LLM proof steps; Pantograph exposes proof-state trees.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Lean 4 + small C++ TCB kernel; LSP/REPL.
* Licensing & supply-chain posture: Lean 4 & Pantograph **Apache-2.0**; LeanDojo-v2 **MIT**.
* Verdict rationale: Out-of-process Tier 2 LSP/REPL oracle inside `ade-sf-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Dependent-type proofs checked by small kernel rejecting hallucinated LLM proof steps; Pantograph exposes proof-state trees.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process Tier 2 LSP/REPL oracle inside `ade-sf-worker`.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Lean 4 & Pantograph **Apache-2.0**; LeanDojo-v2 **MIT**; Lean 4 + small C++ TCB kernel; LSP/REPL) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
