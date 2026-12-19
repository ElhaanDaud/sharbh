# Dagger

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go engine (BuildKit) + GraphQL + Rust SDK
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dagger** (`dagger/dagger`)

---

## Core Concepts & Technical Mechanisms

Programmable container DAG CI with content-addressed caching.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go engine (BuildKit) + GraphQL + Rust SDK.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Optional opaque leaf DAG node via CLI (requires container runtime).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Programmable container DAG CI with content-addressed caching.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional opaque leaf DAG node via CLI (requires container runtime).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0**; Go engine (BuildKit) + GraphQL + Rust SDK) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
