# wasmCloud

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Incubating (Nov 2024), **Apache-2.0**
* **Language / Stack:** **Rust** (`wasmtime`) + NATS `wRPC` lattice
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`wasmCloud`**

---

## Core Concepts & Technical Mechanisms

Distributed WASI 0.2/0.3 component mesh across edge and clusters.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`wasmtime`) + NATS `wRPC` lattice.
* Licensing & supply-chain posture: CNCF Incubating (Nov 2024), **Apache-2.0**.
* Verdict rationale: Optional burst target for `async-distributable` `ade-wit` components gated on patched `wasmtime` CVE floor.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Distributed WASI 0.2/0.3 component mesh across edge and clusters.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional burst target for `async-distributable` `ade-wit` components gated on patched `wasmtime` CVE floor.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Incubating (Nov 2024), **Apache-2.0**; **Rust** (`wasmtime`) + NATS `wRPC` lattice) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
