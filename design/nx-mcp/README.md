# Nx + nx-mcp

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **MIT** *(Nx Cloud optional SaaS)*
* **Language / Stack:** TS + Rust core
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nx + `nx-mcp`**

---

## Core Concepts & Technical Mechanisms

Affected-only DAG execution, local/self-hosted HTTP cache, `nx-mcp`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS + Rust core.
* Licensing & supply-chain posture: **MIT** *(Nx Cloud optional SaaS)*.
* Verdict rationale: Opaque external CLI/MCP for JS/TS and hybrid Cargo workspaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Affected-only DAG execution, local/self-hosted HTTP cache, `nx-mcp`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Opaque external CLI/MCP for JS/TS and hybrid Cargo workspaces.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(Nx Cloud optional SaaS)*; TS + Rust core) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
