# Storybook @storybook/addon-mcp

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MIT**
* **Language / Stack:** TS/Vite HTTP MCP (`localhost:6006/mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Storybook `@storybook/addon-mcp`**

---

## Core Concepts & Technical Mechanisms

Component docs/props, Vite module-graph lookup, preview URLs, Vitest/a11y `test-run`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/Vite HTTP MCP (`localhost:6006/mcp`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Local HTTP MCP target for frontend workspaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Component docs/props, Vite module-graph lookup, preview URLs, Vitest/a11y `test-run`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Local HTTP MCP target for frontend workspaces.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; TS/Vite HTTP MCP (`localhost:6006/mcp`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
