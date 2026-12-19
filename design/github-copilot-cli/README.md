# GitHub Copilot CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary**
* **Language / Stack:** Node.js / binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot CLI**

---

## Core Concepts & Technical Mechanisms

Worktree-aware CLI agent.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Node.js / binary.
* Licensing & supply-chain posture: **Proprietary**.
* Verdict rationale: Optional BYO-subscription CLI escape hatch only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Worktree-aware CLI agent.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional BYO-subscription CLI escape hatch only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary**; Node.js / binary) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
