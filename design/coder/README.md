# Coder

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Core **AGPL-3.0**; enterprise **Commercial**
* **Language / Stack:** Go (`coderd`), Postgres, Terraform, WireGuard
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Coder** (`coder/coder`)

---

## Core Concepts & Technical Mechanisms

Remote devboxes; control-plane keeps LLM keys outside workspaces with Agent Firewall.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go (`coderd`), Postgres, Terraform, WireGuard.
* Licensing & supply-chain posture: Core **AGPL-3.0**; enterprise **Commercial**.
* Verdict rationale: Optional enterprise remote SSH/API provider; never embed AGPL-3.0 `coderd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Remote devboxes; control-plane keeps LLM keys outside workspaces with Agent Firewall.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional enterprise remote SSH/API provider; never embed AGPL-3.0 `coderd`.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core **AGPL-3.0**; enterprise **Commercial**; Go (`coderd`), Postgres, Terraform, WireGuard) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
