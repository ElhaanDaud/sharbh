# Claude Code Security

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** cloud + CLI/plugins
* **Language / Stack:** Cloud + hooks
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code Security**

---

## Core Concepts & Technical Mechanisms

Cross-file semantic vulnerability reasoning.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud + hooks.
* Licensing & supply-chain posture: **Proprietary** cloud + CLI/plugins.
* Verdict rationale: Optional user-invoked external hook only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Cross-file semantic vulnerability reasoning.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional user-invoked external hook only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** cloud + CLI/plugins; Cloud + hooks) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
