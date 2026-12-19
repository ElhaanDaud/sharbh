# sigstore

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** **OpenSSF** (Linux Foundation), **mixed permissive** (`Apache-2.0`, `BSD-3-Clause` for `sigstore-sign`, `MIT`)
* **Language / Stack:** **Rust** pre-1.0 verification crates
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`sigstore` (`sigstore-rs`)**

---

## Core Concepts & Technical Mechanisms

Keyless/offline bundle verification and SLSA/in-toto attestations for `SKILL.md`, WASI plugins, and Factory artifacts.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** pre-1.0 verification crates.
* Licensing & supply-chain posture: **OpenSSF** (Linux Foundation), **mixed permissive** (`Apache-2.0`, `BSD-3-Clause` for `sigstore-sign`, `MIT`).
* Verdict rationale: Feature-gated offline bundle verifier (online Fulcio/Rekor/TUF opt-in only outside `Airgap-Local`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Keyless/offline bundle verification and SLSA/in-toto attestations for `SKILL.md`, WASI plugins, and Factory artifacts.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Feature-gated offline bundle verifier (online Fulcio/Rekor/TUF opt-in only outside `Airgap-Local`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** pre-1.0 verification crates).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
