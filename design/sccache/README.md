# sccache

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** (`RUSTC_WRAPPER` + daemon)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`sccache`** (`mozilla/sccache`)

---

## Core Concepts & Technical Mechanisms

Shares compiled crate/C/C++ artifacts across parallel worktrees (`SCCACHE_BASEDIRS`). **Trap:** fails on Cargo's default `CARGO_INCREMENTAL=1` unless `CARGO_INCREMENTAL=0` or `SCCACHE_ALLOW_INCREMENTAL=cache` is set.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`RUSTC_WRAPPER` + daemon).
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Default external `RUSTC_WRAPPER` invoked by `ade-sf-worker` and Refinery.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Shares compiled crate/C/C++ artifacts across parallel worktrees (`SCCACHE_BASEDIRS`). **Trap:** fails on Cargo's default `CARGO_INCREMENTAL=1` unless `CARGO_INCREMENTAL=0` or `SCCACHE_ALLOW_INCREMENTAL=cache` is set.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Default external `RUSTC_WRAPPER` invoked by `ade-sf-worker` and Refinery.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; **Rust** (`RUSTC_WRAPPER` + daemon)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
