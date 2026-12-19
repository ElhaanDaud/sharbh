# Firecracker

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** VMM + `jailer` (Linux `/dev/kvm`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Firecracker** (`firecracker-microvm/firecracker`)

---

## Core Concepts & Technical Mechanisms

Hardware-virtualized microVMs with dedicated guest kernel and memory/disk snapshots. Requires `/dev/kvm` and guest-kernel CVE patching.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** VMM + `jailer` (Linux `/dev/kvm`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Optional Tier 1 Linux microVM backend via `SandboxProvider` (never linked in `ade-daemon`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Hardware-virtualized microVMs with dedicated guest kernel and memory/disk snapshots. Requires `/dev/kvm` and guest-kernel CVE patching.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional Tier 1 Linux microVM backend via `SandboxProvider` (never linked in `ade-daemon`).
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; **Rust** VMM + `jailer` (Linux `/dev/kvm`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
