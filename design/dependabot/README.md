# Dependabot

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** Core **MIT**; hosted GitHub **Proprietary**
* **Language / Stack:** Ruby (container per ecosystem)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dependabot (`dependabot-core`)**

---

## Core Concepts & Technical Mechanisms

Dependency/security update PR generation across 30+ ecosystems.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Ruby (container per ecosystem).
* Licensing & supply-chain posture: Core **MIT**; hosted GitHub **Proprietary**.
* Verdict rationale: Optional containerized CLI / GitHub PR sync only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Dependency/security update PR generation across 30+ ecosystems.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional containerized CLI / GitHub PR sync only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core **MIT**; hosted GitHub **Proprietary**; Ruby (container per ecosystem)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
