# cedar-policy (Cedar)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox (Oct 2025), **Apache-2.0**
* **Language / Stack:** **Rust** (policy language + evaluator)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`cedar-policy` (Cedar)**

---

## Core Concepts & Technical Mechanisms

Formally analyzable authorization (`forbid`-overrides-`permit`, Z3-verifiable) replacing ad-hoc approval enums.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (policy language + evaluator).
* Licensing & supply-chain posture: CNCF Sandbox (Oct 2025), **Apache-2.0**.
* Verdict rationale: Linked in `ade-daemon` (zero network/daemon overhead) for unified local and cluster policy evaluation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Formally analyzable authorization (`forbid`-overrides-`permit`, Z3-verifiable) replacing ad-hoc approval enums.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked in `ade-daemon` (zero network/daemon overhead) for unified local and cluster policy evaluation.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (policy language + evaluator)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
