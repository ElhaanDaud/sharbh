# Opik (Comet)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Java (Dropwizard), Python (Flask), React, ClickHouse, MySQL, Redis, MinIO
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Opik** (Comet)

---

## Core Concepts & Technical Mechanisms

Apache-2.0 tracing and online/offline LLM evals with OTel.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Java (Dropwizard), Python (Flask), React, ClickHouse, MySQL, Redis, MinIO.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional external OTLP sink (multi-service stack excluded locally).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Apache-2.0 tracing and online/offline LLM evals with OTel.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external OTLP sink (multi-service stack excluded locally).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Java (Dropwizard), Python (Flask), React, ClickHouse, MySQL, Redis, MinIO) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
