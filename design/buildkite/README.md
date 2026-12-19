# Buildkite

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** SaaS **Proprietary**; `agent` & `buildkite-mcp-server` **MIT**
* **Language / Stack:** SaaS + Go binaries
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buildkite**

---

## Core Concepts & Technical Mechanisms

Token-bounded CI failure inspection (`get_build_failure_summary`, log search).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: SaaS + Go binaries.
* Licensing & supply-chain posture: SaaS **Proprietary**; `agent` & `buildkite-mcp-server` **MIT**.
* Verdict rationale: Optional external MCP CI integration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Token-bounded CI failure inspection (`get_build_failure_summary`, log search).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external MCP CI integration.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (SaaS **Proprietary**; `agent` & `buildkite-mcp-server` **MIT**; SaaS + Go binaries) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
