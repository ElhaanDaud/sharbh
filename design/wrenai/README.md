# WrenAI

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** `core/`/`sdk/`/`skills/` **Apache-2.0**; `docs/` `CC-BY-4.0`; root carries preemptive **`LICENSE-AGPL-3.0`**
* **Language / Stack:** Rust (`wren-core` DataFusion) + Python + TS/Next.js
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **WrenAI** (`Canner/WrenAI`)

---

## Core Concepts & Technical Mechanisms

Git-friendly MDL YAML semantic layer over 22+ DBs + MCP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust (`wren-core` DataFusion) + Python + TS/Next.js.
* Licensing & supply-chain posture: `core/`/`sdk/`/`skills/` **Apache-2.0**; `docs/` `CC-BY-4.0`; root carries preemptive **`LICENSE-AGPL-3.0`**.
* Verdict rationale: External MCP only; per-package manifests authoritative, AGPL-3.0 paths excluded.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Git-friendly MDL YAML semantic layer over 22+ DBs + MCP.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External MCP only; per-package manifests authoritative, AGPL-3.0 paths excluded.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (`core/`/`sdk/`/`skills/` **Apache-2.0**; `docs/` `CC-BY-4.0`; root carries preemptive **`LICENSE-AGPL-3.0`**; Rust (`wren-core` DataFusion) + Python + TS/Next.js) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
