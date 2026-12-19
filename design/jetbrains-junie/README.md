# JetBrains Junie / AI Assistant

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** *(Mellum MoE weights **Apache-2.0**)*
* **Language / Stack:** JVM/Kotlin IDE, Junie CLI (`--acp true`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JetBrains Junie / AI Assistant**

---

## Core Concepts & Technical Mechanisms

Co-steward of **ACP**; autonomous planning/CI loops; open-weight Mellum 12B MoE models for FIM/RAG.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: JVM/Kotlin IDE, Junie CLI (`--acp true`).
* Licensing & supply-chain posture: **Proprietary** *(Mellum MoE weights **Apache-2.0**)*.
* Verdict rationale: Optional ACP escape hatch (`junie --acp true`); Apache-2.0 Mellum weights downloadable for local inference.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Co-steward of **ACP**; autonomous planning/CI loops; open-weight Mellum 12B MoE models for FIM/RAG.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional ACP escape hatch (`junie --acp true`); Apache-2.0 Mellum weights downloadable for local inference.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** *(Mellum MoE weights **Apache-2.0**)*; JVM/Kotlin IDE, Junie CLI (`--acp true`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
