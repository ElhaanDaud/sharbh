# kube-rs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** **Rust** (Tokio client + controller runtime)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`kube-rs`**

---

## Core Concepts & Technical Mechanisms

Async Kubernetes client and CRD controller runtime.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Tokio client + controller runtime).
* Licensing & supply-chain posture: CNCF Sandbox, **Apache-2.0**.
* Verdict rationale: Compiled exclusively inside lazy `ade-cluster-bridge` binary (zero K8s deps in default `ade-daemon`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Async Kubernetes client and CRD controller runtime.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Compiled exclusively inside lazy `ade-cluster-bridge` binary (zero K8s deps in default `ade-daemon`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (Tokio client + controller runtime)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
