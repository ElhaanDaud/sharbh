# Apple Containerization

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Swift + `Virtualization.framework` (`vminitd`, `virtiofs`, `virtio-blk`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apple Containerization (`apple/containerization`)**

---

## Core Concepts & Technical Mechanisms

MicroVM-per-container hardware isolation for **OCI Linux** guests. Requires **macOS 26+ on Apple Silicon**; cannot run native macOS builds (Xcode, `codesign`, Metal).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Swift + `Virtualization.framework` (`vminitd`, `virtiofs`, `virtio-blk`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Optional Tier 1 macOS Linux-guest sandbox via CLI/helper; probe OS version/arch in `ade doctor`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: MicroVM-per-container hardware isolation for **OCI Linux** guests. Requires **macOS 26+ on Apple Silicon**; cannot run native macOS builds (Xcode, `codesign`, Metal).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional Tier 1 macOS Linux-guest sandbox via CLI/helper; probe OS version/arch in `ade doctor`.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; Swift + `Virtualization.framework` (`vminitd`, `virtiofs`, `virtio-blk`)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
