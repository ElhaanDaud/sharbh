# Claude Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary** *(`claude-agent-acp` wrapper **Apache-2.0**)*
* **Language / Stack:** Bun / Node.js
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Code**

---

## Core Concepts & Technical Mechanisms

Domain-filtered shell sandboxes and hooks.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Bun / Node.js.
* Licensing & supply-chain posture: **Proprietary** *(`claude-agent-acp` wrapper **Apache-2.0**)*.
* Verdict rationale: Optional BYO-subscription ACP/MCP escape hatch only; never Sharbh's primary engine.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Domain-filtered shell sandboxes and hooks.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional BYO-subscription ACP/MCP escape hatch only; never Sharbh's primary engine.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** *(`claude-agent-acp` wrapper **Apache-2.0**)*; Bun / Node.js) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
