# Snyk Agentic Security

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** cloud + CLI/MCP
* **Language / Stack:** Cloud + CLI/MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Snyk Agentic Security**

---

## Core Concepts & Technical Mechanisms

MCP/skill supply-chain audits and Agent Fix.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud + CLI/MCP.
* Licensing & supply-chain posture: **Proprietary** cloud + CLI/MCP.
* Verdict rationale: Optional enterprise/user-invoked external hook only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: MCP/skill supply-chain audits and Agent Fix.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional enterprise/user-invoked external hook only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** cloud + CLI/MCP; Cloud + CLI/MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
