# Langfuse

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **MIT** core + commercial `ee/` *(ClickHouse acq. Jan 2026)*
* **Language / Stack:** TS/Next.js, Node, Postgres, ClickHouse, Redis, S3
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Langfuse**

---

## Core Concepts & Technical Mechanisms

Trace/span analytics, prompt versioning, datasets, LLM-as-a-judge; OTLP `/api/public/otel`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/Next.js, Node, Postgres, ClickHouse, Redis, S3.
* Licensing & supply-chain posture: **MIT** core + commercial `ee/` *(ClickHouse acq. Jan 2026)*.
* Verdict rationale: Optional external self-hosted OTLP sink only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Trace/span analytics, prompt versioning, datasets, LLM-as-a-judge; OTLP `/api/public/otel`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external self-hosted OTLP sink only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** core + commercial `ee/` *(ClickHouse acq. Jan 2026)*; TS/Next.js, Node, Postgres, ClickHouse, Redis, S3) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
