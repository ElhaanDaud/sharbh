# Bubblewrap

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **LGPL-2.1+**
* **Language / Stack:** C CLI binary (Linux namespaces)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bubblewrap (`bwrap`)**

---

## Core Concepts & Technical Mechanisms

Unprivileged mount/user/PID/net/IPC namespaces. Blocked out of the box on Ubuntu 23.10+/24.04+ default `kernel.apparmor_restrict_unprivileged_userns=1` without a root AppArmor profile.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C CLI binary (Linux namespaces).
* Licensing & supply-chain posture: Open-source, **LGPL-2.1+**.
* Verdict rationale: Out-of-process CLI (zero LGPL linking); probe `userns` in `ade doctor` and fail closed.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Unprivileged mount/user/PID/net/IPC namespaces. Blocked out of the box on Ubuntu 23.10+/24.04+ default `kernel.apparmor_restrict_unprivileged_userns=1` without a root AppArmor profile.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Out-of-process CLI (zero LGPL linking); probe `userns` in `ade doctor` and fail closed.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **LGPL-2.1+**; C CLI binary (Linux namespaces)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
