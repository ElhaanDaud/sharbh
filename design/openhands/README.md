# OpenHands

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Dual: **MIT** core; **PolyForm Free Trial** enterprise
* **Language / Stack:** Python V1 SDK (`agent_server`), React/TS, optional Docker/K8s
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenHands**

---

## Core Concepts & Technical Mechanisms

Opt-in sandboxing; stateless REST/WebSocket agent server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python V1 SDK (`agent_server`), React/TS, optional Docker/K8s.
* Licensing & supply-chain posture: Dual: **MIT** core; **PolyForm Free Trial** enterprise.
* Verdict rationale: Optional external REST/WebSocket or MCP bridge for remote container tasks; keep Python/PolyForm out of core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Opt-in sandboxing; stateless REST/WebSocket agent server.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external REST/WebSocket or MCP bridge for remote container tasks; keep Python/PolyForm out of core.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Dual: **MIT** core; **PolyForm Free Trial** enterprise; Python V1 SDK (`agent_server`), React/TS, optional Docker/K8s) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
