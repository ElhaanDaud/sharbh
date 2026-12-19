# Arize Phoenix

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **ELv2** server; clients & OpenInference **Apache-2.0**
* **Language / Stack:** Python (FastAPI/GraphQL), React, SQLite/Postgres
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Arize Phoenix**

---

## Core Concepts & Technical Mechanisms

Single-container OTLP collector (`~/.phoenix/` SQLite), evals, `/mcp`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python (FastAPI/GraphQL), React, SQLite/Postgres.
* Licensing & supply-chain posture: **ELv2** server; clients & OpenInference **Apache-2.0**.
* Verdict rationale: Never bundle ELv2 server; emit Apache-2.0 OpenInference/OTLP spans optionally to a user-started instance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Single-container OTLP collector (`~/.phoenix/` SQLite), evals, `/mcp`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Never bundle ELv2 server; emit Apache-2.0 OpenInference/OTLP spans optionally to a user-started instance.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**ELv2** server; clients & OpenInference **Apache-2.0**; Python (FastAPI/GraphQL), React, SQLite/Postgres) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
