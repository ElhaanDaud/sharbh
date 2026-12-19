# Theia IDE / Theia AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **EPL-2.0**
* **Language / Stack:** TypeScript, Monaco, Electron/Browser
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Theia IDE / Theia AI**

---

## Core Concepts & Technical Mechanisms

Vendor-neutral IDE platform with Open VSX, BYOK/Ollama, MCP host, `AGENTS.md`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript, Monaco, Electron/Browser.
* Licensing & supply-chain posture: Open-source, **EPL-2.0**.
* Verdict rationale: EPL-2.0 and Electron prevent embedding; optional MCP/Open VSX interop only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Vendor-neutral IDE platform with Open VSX, BYOK/Ollama, MCP host, `AGENTS.md`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** EPL-2.0 and Electron prevent embedding; optional MCP/Open VSX interop only.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **EPL-2.0**; TypeScript, Monaco, Electron/Browser) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
