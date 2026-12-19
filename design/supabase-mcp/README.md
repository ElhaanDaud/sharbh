# Supabase MCP

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **Apache-2.0** *(Cloud SaaS separate)*
* **Language / Stack:** TS MCP + Docker local stack
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Supabase MCP** (`supabase/mcp`)

---

## Core Concepts & Technical Mechanisms

`read_only=true` enforcement, feature scoping, branching tools (offline branching without cloud unverified).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS MCP + Docker local stack.
* Licensing & supply-chain posture: **Apache-2.0** *(Cloud SaaS separate)*.
* Verdict rationale: External MCP bridge for Supabase repos.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: `read_only=true` enforcement, feature scoping, branching tools (offline branching without cloud unverified).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External MCP bridge for Supabase repos.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0** *(Cloud SaaS separate)*; TS MCP + Docker local stack) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
