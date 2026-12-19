# Bevy BRP / bevy_brp_mcp

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`bevy_remote` JSON-RPC HTTP `:15702`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bevy BRP / `bevy_brp_mcp`**

---

## Core Concepts & Technical Mechanisms

Live ECS entity/component/resource query and mutation, app launch/discovery, logs, input/screenshot hooks (`bevy_brp_extras`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`bevy_remote` JSON-RPC HTTP `:15702`).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Out-of-process HTTP/JSON-RPC MCP target for live Bevy game/graphics debugging.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Live ECS entity/component/resource query and mutation, app launch/discovery, logs, input/screenshot hooks (`bevy_brp_extras`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process HTTP/JSON-RPC MCP target for live Bevy game/graphics debugging.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT OR Apache-2.0**; **Rust** (`bevy_remote` JSON-RPC HTTP `:15702`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
