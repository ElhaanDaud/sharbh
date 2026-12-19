# Jujutsu

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0** (`jj-lib` `=0.48.x`, unstable API)
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jujutsu (`jj` / `jj-lib`)**

---

## Core Concepts & Technical Mechanisms

Git-compatible DVCS, working-copy-as-commit, structured conflicts, op-log + undo, format-independent `ChangeId`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **Apache-2.0** (`jj-lib` `=0.48.x`, unstable API).
* Verdict rationale: Out-of-process `jj` CLI is stable boundary (`jj-lib` pinned exact `=0.48.x` only if profiled).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Git-compatible DVCS, working-copy-as-commit, structured conflicts, op-log + undo, format-independent `ChangeId`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process `jj` CLI is stable boundary (`jj-lib` pinned exact `=0.48.x` only if profiled).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0** (`jj-lib` `=0.48.x`, unstable API); **Rust**) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
