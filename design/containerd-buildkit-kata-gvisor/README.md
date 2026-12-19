# containerd / BuildKit / Kata Containers / gVisor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated / **Apache-2.0**
* **Language / Stack:** Go / Rust / C
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`containerd` / `BuildKit` / `Kata Containers` / `gVisor`**

---

## Core Concepts & Technical Mechanisms

Standard OCI execution, DAG caching, hardware-VM (`Kata`), and user-space kernel (`gVisor`) sandboxes.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go / Rust / C.
* Licensing & supply-chain posture: CNCF Graduated / **Apache-2.0**.
* Verdict rationale: Standard OCI/sandbox runtime layer for Linux container and cluster backends.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Standard OCI execution, DAG caching, hardware-VM (`Kata`), and user-space kernel (`gVisor`) sandboxes.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Standard OCI/sandbox runtime layer for Linux container and cluster backends.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (CNCF Graduated / **Apache-2.0**; Go / Rust / C) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
