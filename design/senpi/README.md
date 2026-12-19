# senpi

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Bun (fork of `badlogic/pi-mono`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`senpi`** (`code-yeongyu/senpi`)

---

## Core Concepts & Technical Mechanisms

Extension-friendly standalone runtime powering `OmO` (`omo` v5.x CLI).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript / Bun (fork of `badlogic/pi-mono`).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: External TS runtime only; Sharbh runs its own pure-Rust `ade-agent-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Extension-friendly standalone runtime powering `OmO` (`omo` v5.x CLI).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External TS runtime only; Sharbh runs its own pure-Rust `ade-agent-worker`.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; TypeScript / Bun (fork of `badlogic/pi-mono`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
