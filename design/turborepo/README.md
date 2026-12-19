# Turborepo

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **MIT** *(Vercel Remote Cache optional SaaS)*
* **Language / Stack:** Rust core
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Turborepo**

---

## Core Concepts & Technical Mechanisms

Content-addressed JS/TS monorepo task cache.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust core.
* Licensing & supply-chain posture: **MIT** *(Vercel Remote Cache optional SaaS)*.
* Verdict rationale: Opaque external CLI for JS/TS monorepos.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Content-addressed JS/TS monorepo task cache.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Opaque external CLI for JS/TS monorepos.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** *(Vercel Remote Cache optional SaaS)*; Rust core) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
