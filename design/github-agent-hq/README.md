# GitHub Agent HQ / Mission Control

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** **Proprietary** SaaS
* **Language / Stack:** GitHub.com, Actions, VS Code, CLI, Mobile
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Agent HQ / Mission Control**

---

## Core Concepts & Technical Mechanisms

Multi-agent aggregator outputting PRs with pause/refine/restart and CodeQL/RBAC gates.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: GitHub.com, Actions, VS Code, CLI, Mobile.
* Licensing & supply-chain posture: **Proprietary** SaaS.
* Verdict rationale: Optional GitHub issue/PR/check-run API sync only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Multi-agent aggregator outputting PRs with pause/refine/restart and CodeQL/RBAC gates.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional GitHub issue/PR/check-run API sync only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** SaaS; GitHub.com, Actions, VS Code, CLI, Mobile) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
