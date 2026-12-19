# Meta Infer

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT**
* **Language / Stack:** OCaml/OPAM (Pulse; experimental Charon Rust frontend v1.3.0)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Meta Infer** (`meta/infer`)

---

## Core Concepts & Technical Mechanisms

Compositional separation-logic analysis for C/C++/Java/ObjC.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: OCaml/OPAM (Pulse; experimental Charon Rust frontend v1.3.0).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional external CLI for companion C/C++/Java/ObjC codebases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Compositional separation-logic analysis for C/C++/Java/ObjC.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external CLI for companion C/C++/Java/ObjC codebases.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT**; OCaml/OPAM (Pulse; experimental Charon Rust frontend v1.3.0)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
