# Dafny

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT** *(Boogie/Z3 MIT)*
* **Language / Stack:** C#/.NET -> Boogie -> Z3 -> Rust (`-t:rs`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dafny** (`dafny-lang/dafny`)

---

## Core Concepts & Technical Mechanisms

Verification-aware language compiling specs to Rust (`dafny_runtime`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C#/.NET -> Boogie -> Z3 -> Rust (`-t:rs`).
* Licensing & supply-chain posture: **MIT** *(Boogie/Z3 MIT)*.
* Verdict rationale: Optional external spec-to-Rust compiler avoiding mandatory .NET runtime.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Verification-aware language compiling specs to Rust (`dafny_runtime`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external spec-to-Rust compiler avoiding mandatory .NET runtime.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(Boogie/Z3 MIT)*; C#/.NET -> Boogie -> Z3 -> Rust (`-t:rs`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
