# Git 3.0 CLI & Spec

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** Spec public; `git` CLI **`GPL-2.0`**
* **Language / Stack:** C + Rust build components
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Git 3.0 CLI & Spec** (`BreakingChanges.adoc`)

---

## Core Concepts & Technical Mechanisms

SHA-256 default (64-char OID), `reftable` refs, `main` default, `safe.bareRepository=explicit`, legacy `grafts`/`git-pack-redundant` removed. SHA-1 and SHA-256 repos cannot push/pull directly.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C + Rust build components.
* Licensing & supply-chain posture: Spec public; `git` CLI **`GPL-2.0`**.
* Verdict rationale: Out-of-process `git` CLI is write authority (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path); initialize new repos as SHA-1 unless opted in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: SHA-256 default (64-char OID), `reftable` refs, `main` default, `safe.bareRepository=explicit`, legacy `grafts`/`git-pack-redundant` removed. SHA-1 and SHA-256 repos cannot push/pull directly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process `git` CLI is write authority (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path); initialize new repos as SHA-1 unless opted in.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Spec public; `git` CLI **`GPL-2.0`**; C + Rust build components) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
