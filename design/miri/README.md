# Miri

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** Rust nightly MIR interpreter (`rustup` component)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Miri`** (`rust-lang/miri`)

---

## Core Concepts & Technical Mechanisms

Detects UB, out-of-bounds, uninit reads, data races, and Stacked/Tree Borrows aliasing bugs in `unsafe` Rust leaf crates.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust nightly MIR interpreter (`rustup` component).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: External CLI invoked via `cargo +nightly miri` in Tier 1 verification over `ade-sandbox-sys` and `unsafe` leaf crates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Detects UB, out-of-bounds, uninit reads, data races, and Stacked/Tree Borrows aliasing bugs in `unsafe` Rust leaf crates.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External CLI invoked via `cargo +nightly miri` in Tier 1 verification over `ade-sandbox-sys` and `unsafe` leaf crates.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT OR Apache-2.0**; Rust nightly MIR interpreter (`rustup` component)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
