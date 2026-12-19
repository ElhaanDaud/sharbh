# Drizzle

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** Core ORM **Apache-2.0** *(Drizzle Studio **Proprietary**)*
* **Language / Stack:** TS / Node.js
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Drizzle**

---

## Core Concepts & Technical Mechanisms

`drizzle-kit` TS-to-SQL deterministic migrations.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS / Node.js.
* Licensing & supply-chain posture: Core ORM **Apache-2.0** *(Drizzle Studio **Proprietary**)*.
* Verdict rationale: CLI interop only; closed Drizzle Studio disqualified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: `drizzle-kit` TS-to-SQL deterministic migrations.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** CLI interop only; closed Drizzle Studio disqualified.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core ORM **Apache-2.0** *(Drizzle Studio **Proprietary**)*; TS / Node.js) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
