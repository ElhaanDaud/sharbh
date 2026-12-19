# Dolt / DoltgreSQL + dolt-mcp

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go (MySQL-wire Dolt, Postgres-wire DoltgreSQL, MCP)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dolt / DoltgreSQL + `dolt-mcp`**

---

## Core Concepts & Technical Mechanisms

Offline Git-like relational DB branching, commits, diffs, merges. **Limit:** DoltgreSQL 1.0 (Aug 2026) is a Go rewrite over prolly trees; cannot load C `.so` Postgres extensions (`PostGIS`, `pgcrypto`, `pgvector`) — use logical replication when native extensions are needed.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go (MySQL-wire Dolt, Postgres-wire DoltgreSQL, MCP).
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional out-of-process DB-per-worktree backend behind `DbBranchProvider` with dynamic sockets and lease GC.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Offline Git-like relational DB branching, commits, diffs, merges. **Limit:** DoltgreSQL 1.0 (Aug 2026) is a Go rewrite over prolly trees; cannot load C `.so` Postgres extensions (`PostGIS`, `pgcrypto`, `pgvector`) — use logical replication when native extensions are needed.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional out-of-process DB-per-worktree backend behind `DbBranchProvider` with dynamic sockets and lease GC.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Go (MySQL-wire Dolt, Postgres-wire DoltgreSQL, MCP)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
