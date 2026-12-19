# Temporal

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT** (`sdk-core` Rust)
* **Language / Stack:** Go server + Rust SDK
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Temporal**

---

## Core Concepts & Technical Mechanisms

Distributed deterministic replay for long-running enterprise workflows.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go server + Rust SDK.
* Licensing & supply-chain posture: **MIT** (`sdk-core` Rust).
* Verdict rationale: Optional external team backend only; local mode uses SQLite checkpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Distributed deterministic replay for long-running enterprise workflows.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external team backend only; local mode uses SQLite checkpoints.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT** (`sdk-core` Rust); Go server + Rust SDK) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
