# Bazel

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **Apache-2.0** *(some installer/classpath items GPLv2+CE)*
* **Language / Stack:** Java (Skyframe) + Starlark
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bazel** (`bazelbuild/bazel`)

---

## Core Concepts & Technical Mechanisms

Hermetic action graphs and canonical REAPI/CAS/AC protocol across BuildBuddy/NativeLink/Buildbarn.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Java (Skyframe) + Starlark.
* Licensing & supply-chain posture: **Apache-2.0** *(some installer/classpath items GPLv2+CE)*.
* Verdict rationale: External CLI/REAPI bridge for existing Bazel repos without JVM overhead in core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Hermetic action graphs and canonical REAPI/CAS/AC protocol across BuildBuddy/NativeLink/Buildbarn.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External CLI/REAPI bridge for existing Bazel repos without JVM overhead in core.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0** *(some installer/classpath items GPLv2+CE)*; Java (Skyframe) + Starlark) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
