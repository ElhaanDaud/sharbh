# Neon

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** `neon` **Apache-2.0**; MCP **MIT** *(Databricks acq. May 2025; managed SaaS)*
* **Language / Stack:** Rust/C storage + TS MCP + `neon_local` Docker proxy
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Neon** (`neon`, `mcp-server-neon`)

---

## Core Concepts & Technical Mechanisms

Copy-on-write Postgres branching (`<500 ms`); requires cloud control plane.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust/C storage + TS MCP + `neon_local` Docker proxy.
* Licensing & supply-chain posture: `neon` **Apache-2.0**; MCP **MIT** *(Databricks acq. May 2025; managed SaaS)*.
* Verdict rationale: Optional `DbBranchProvider` backend for Neon accounts (marked `Degraded` offline).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Copy-on-write Postgres branching (`<500 ms`); requires cloud control plane.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional `DbBranchProvider` backend for Neon accounts (marked `Degraded` offline).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (`neon` **Apache-2.0**; MCP **MIT** *(Databricks acq. May 2025; managed SaaS)*; Rust/C storage + TS MCP + `neon_local` Docker proxy) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
