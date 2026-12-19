# E2B

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go, Firecracker, `userfaultfd` lazy paging, `nftables`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **E2B** (`e2b-dev/runtime`)

---

## Core Concepts & Technical Mechanisms

~150 ms snapshot restore, pause/resume, live sandbox forking, SNI/Host egress firewall.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go, Firecracker, `userfaultfd` lazy paging, `nftables`.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Optional remote Linux cloud microVM backend; SNI/Host egress concept implemented locally.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: ~150 ms snapshot restore, pause/resume, live sandbox forking, SNI/Host egress firewall.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional remote Linux cloud microVM backend; SNI/Host egress concept implemented locally.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; Go, Firecracker, `userfaultfd` lazy paging, `nftables`) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
