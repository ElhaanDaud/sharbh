# ToolHive

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go (`thv` CLI, desktop, K8s operator, `toolhive-core`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ToolHive** (`stacklok/toolhive`)

---

## Core Concepts & Technical Mechanisms

Runs each MCP server inside an isolated container; OS-keyring master key + Argon2id key derivation (never place plaintext secrets in child `/proc/<pid>/environ`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go (`thv` CLI, desktop, K8s operator, `toolhive-core`).
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional out-of-process container MCP host; Sharbh uses a short-lived Argon2id helper + host credential-injecting egress proxy locally.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Runs each MCP server inside an isolated container; OS-keyring master key + Argon2id key derivation (never place plaintext secrets in child `/proc/<pid>/environ`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional out-of-process container MCP host; Sharbh uses a short-lived Argon2id helper + host credential-injecting egress proxy locally.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Go (`thv` CLI, desktop, K8s operator, `toolhive-core`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
