# Shannon

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Core **AGPL-3.0** + Pro
* **Language / Stack:** TypeScript
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Shannon** (`KeygraphHQ/shannon`)

---

## Core Concepts & Technical Mechanisms

White-box web/API multi-agent pentest emitting SARIF/Markdown.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript.
* Licensing & supply-chain posture: Core **AGPL-3.0** + Pro.
* Verdict rationale: External subprocess emitting SARIF only (zero AGPL-3.0 code reuse).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: White-box web/API multi-agent pentest emitting SARIF/Markdown.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External subprocess emitting SARIF only (zero AGPL-3.0 code reuse).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Core **AGPL-3.0** + Pro; TypeScript) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
