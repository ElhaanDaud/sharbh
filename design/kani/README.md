# Kani

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** Kani **MIT OR Apache-2.0** *(backend **CBMC = BSD-4-Clause**)*
* **Language / Stack:** Rust MIR driver + CBMC
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kani** (`model-checking/kani`)

---

## Core Concepts & Technical Mechanisms

Bit-precise bounded model checking (`cargo kani`) over symbolic inputs.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust MIR driver + CBMC.
* Licensing & supply-chain posture: Kani **MIT OR Apache-2.0** *(backend **CBMC = BSD-4-Clause**)*.
* Verdict rationale: User-installed out-of-process CLI only; never distribute `BSD-4-Clause` CBMC inside Sharbh release artifacts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Bit-precise bounded model checking (`cargo kani`) over symbolic inputs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** User-installed out-of-process CLI only; never distribute `BSD-4-Clause` CBMC inside Sharbh release artifacts.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Kani **MIT OR Apache-2.0** *(backend **CBMC = BSD-4-Clause**)*; Rust MIR driver + CBMC) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
