# Buck2

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** + `starlark-rust`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buck2** (`meta/buck2`)

---

## Core Concepts & Technical Mechanisms

Hermetic monorepo builds with **REAPI** + **BwoB** cutting local disk I/O across parallel worktrees.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** + `starlark-rust`.
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Out-of-process build daemon bridge for polyglot/REAPI workspaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Hermetic monorepo builds with **REAPI** + **BwoB** cutting local disk I/O across parallel worktrees.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process build daemon bridge for polyglot/REAPI workspaces.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT OR Apache-2.0**; **Rust** + `starlark-rust`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
