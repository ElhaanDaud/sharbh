# k3s / kind / Cilium / Tetragon / Prometheus

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF / **Apache-2.0**
* **Language / Stack:** Go / eBPF / metrics
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`**

---

## Core Concepts & Technical Mechanisms

Local/cluster K8s (`k3s`/`kind`), eBPF egress/runtime policy (`Cilium`/`Tetragon`), metrics scraping (`Prometheus`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go / eBPF / metrics.
* Licensing & supply-chain posture: CNCF / **Apache-2.0**.
* Verdict rationale: Optional local-cluster dev testing and production eBPF security/metrics plane.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Local/cluster K8s (`k3s`/`kind`), eBPF egress/runtime policy (`Cilium`/`Tetragon`), metrics scraping (`Prometheus`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional local-cluster dev testing and production eBPF security/metrics plane.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF / **Apache-2.0**; Go / eBPF / metrics) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
