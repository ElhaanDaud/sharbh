# Atlas Community

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** Source/Community **Apache-2.0**; **default prebuilt binaries = Ariga EULA**
* **Language / Stack:** Go CLI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Atlas Community** (`ariga/atlas`)

---

## Core Concepts & Technical Mechanisms

Declarative `schema diff` / `migrate` (Community source omits several drivers/features present in EULA binary).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go CLI.
* Licensing & supply-chain posture: Source/Community **Apache-2.0**; **default prebuilt binaries = Ariga EULA**.
* Verdict rationale: Invoke source-built Apache-2.0 Community binary only; never bundle EULA installers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Declarative `schema diff` / `migrate` (Community source omits several drivers/features present in EULA binary).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoke source-built Apache-2.0 Community binary only; never bundle EULA installers.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Source/Community **Apache-2.0**; **default prebuilt binaries = Ariga EULA**; Go CLI) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
