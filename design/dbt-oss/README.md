# dbt OSS v2.0 + dbt-mcp

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** `dbt OSS` **Apache-2.0** *(mid-2026 merge of `dbt-fusion`; proprietary Fusion binary excluded; **`dbt-mcp` license unverified**)*
* **Language / Stack:** **Rust** (v2.0 engine) + MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dbt OSS v2.0 + `dbt-mcp`**

---

## Core Concepts & Technical Mechanisms

Compiled SQL DAGs, lineage graphs, semantic-layer inspection.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (v2.0 engine) + MCP server.
* Licensing & supply-chain posture: `dbt OSS` **Apache-2.0** *(mid-2026 merge of `dbt-fusion`; proprietary Fusion binary excluded; **`dbt-mcp` license unverified**)*.
* Verdict rationale: Opaque leaf DAG node via CLI; verify `dbt-mcp` license before recommending or bundling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Compiled SQL DAGs, lineage graphs, semantic-layer inspection.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Opaque leaf DAG node via CLI; verify `dbt-mcp` license before recommending or bundling.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (`dbt OSS` **Apache-2.0** *(mid-2026 merge of `dbt-fusion`; proprietary Fusion binary excluded; **`dbt-mcp` license unverified**)*; **Rust** (v2.0 engine) + MCP server) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
