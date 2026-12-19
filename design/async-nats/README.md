# async-nats

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** **Rust** client
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`async-nats`**

---

## Core Concepts & Technical Mechanisms

JetStream, KV, and Object Store client scaling event bus to multi-node clusters.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** client.
* Licensing & supply-chain posture: CNCF Graduated, **Apache-2.0**.
* Verdict rationale: Compiled exclusively inside `ade-cluster-bridge` behind `ClusterEventBus` (separate from `LocalIpcTransport`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: JetStream, KV, and Object Store client scaling event bus to multi-node clusters.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Compiled exclusively inside `ade-cluster-bridge` behind `ClusterEventBus` (separate from `LocalIpcTransport`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** client).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
