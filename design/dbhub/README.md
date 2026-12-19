# DBHub

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **MIT**
* **Language / Stack:** TypeScript MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DBHub** (`bytebase/dbhub`)

---

## Core Concepts & Technical Mechanisms

Universal DB MCP enforcing `readonly=true` via SQL AST parser (`libpg-query`) + DB-level read-only transactions + `max_rows` + `explain_sql`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript MCP server.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: External MIT MCP gateway; AST + engine read-only backstop pattern implemented natively in Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Universal DB MCP enforcing `readonly=true` via SQL AST parser (`libpg-query`) + DB-level read-only transactions + `max_rows` + `explain_sql`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External MIT MCP gateway; AST + engine read-only backstop pattern implemented natively in Rust.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; TypeScript MCP server) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
