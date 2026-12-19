# Verus

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT** *(Z3 MIT; logos `CC-BY-4.0`)*
* **Language / Stack:** Rust (`rustc` fork driver) + Z3
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Verus** (`verus-lang/verus`)

---

## Core Concepts & Technical Mechanisms

In-place deductive verification of safe/`unsafe` Rust (`requires`/`ensures`, ghost code). `async`/`Pin` unsupported; `dyn Trait` partial support; requires isolated pinned `rust-toolchain.toml`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust (`rustc` fork driver) + Z3.
* Licensing & supply-chain posture: **MIT** *(Z3 MIT; logos `CC-BY-4.0`)*.
* Verdict rationale: External Tier 2 CLI verifier for critical synchronous Rust leaf modules.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: In-place deductive verification of safe/`unsafe` Rust (`requires`/`ensures`, ghost code). `async`/`Pin` unsupported; `dyn Trait` partial support; requires isolated pinned `rust-toolchain.toml`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External Tier 2 CLI verifier for critical synchronous Rust leaf modules.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(Z3 MIT; logos `CC-BY-4.0`)*; Rust (`rustc` fork driver) + Z3) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
