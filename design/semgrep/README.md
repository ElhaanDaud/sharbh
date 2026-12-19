# Semgrep CE / Pro

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** CE **LGPL-2.1**; Pro **Proprietary**; **Semgrep Rules License v1.0**
* **Language / Stack:** OCaml/Python CLI + cloud
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Semgrep CE / Pro**

---

## Core Concepts & Technical Mechanisms

Interprocedural taint analysis + OWASP Agentic Top 10 rules.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: OCaml/Python CLI + cloud.
* Licensing & supply-chain posture: CE **LGPL-2.1**; Pro **Proprietary**; **Semgrep Rules License v1.0**.
* Verdict rationale: User-installed CLI emitting SARIF only; never bundle binaries or Rules License v1.0 packs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Interprocedural taint analysis + OWASP Agentic Top 10 rules.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** User-installed CLI emitting SARIF only; never bundle binaries or Rules License v1.0 packs.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CE **LGPL-2.1**; Pro **Proprietary**; **Semgrep Rules License v1.0**; OCaml/Python CLI + cloud) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
