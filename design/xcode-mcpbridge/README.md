# Xcode Intelligence / xcrun mcpbridge

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **Proprietary** (Apple EULA)
* **Language / Stack:** Swift/Obj-C, XPC, `xcrun mcpbridge` stdio MCP
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Xcode Intelligence / `xcrun mcpbridge`**

---

## Core Concepts & Technical Mechanisms

Xcode 26+ MCP exposing schemes, builds, tests, diagnostics, SwiftUI Previews (Apple Silicon macOS only).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Swift/Obj-C, XPC, `xcrun mcpbridge` stdio MCP.
* Licensing & supply-chain posture: **Proprietary** (Apple EULA).
* Verdict rationale: Optional macOS-only stdio MCP target when Xcode is installed.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Xcode 26+ MCP exposing schemes, builds, tests, diagnostics, SwiftUI Previews (Apple Silicon macOS only).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional macOS-only stdio MCP target when Xcode is installed.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** (Apple EULA); Swift/Obj-C, XPC, `xcrun mcpbridge` stdio MCP) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
