# Kimi Code CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **MIT**
* **Language / Stack:** Node.js / TS
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kimi Code CLI**

---

## Core Concepts & Technical Mechanisms

ACP entrypoint, MCP, subagents.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Node.js / TS.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional BYO-subscription ACP escape hatch only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: ACP entrypoint, MCP, subagents.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional BYO-subscription ACP escape hatch only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; Node.js / TS) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
