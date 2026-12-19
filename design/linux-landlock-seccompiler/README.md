# Linux Landlock + seccompiler

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause**
* **Language / Stack:** **Rust** crates calling Linux LSM/BPF syscalls
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Linux Landlock + `seccompiler`**

---

## Core Concepts & Technical Mechanisms

Unprivileged, daemonless process confinement. Landlock FS requires Linux `5.13+`; TCP rules require Linux `6.7+`; post-fork requires `unsafe CommandExt::pre_exec` leaf trampoline.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** crates calling Linux LSM/BPF syscalls.
* Licensing & supply-chain posture: `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause**.
* Verdict rationale: Core Tier 2 Linux confinement inside audited `ade-sandbox-sys` with ABI probing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Unprivileged, daemonless process confinement. Landlock FS requires Linux `5.13+`; TCP rules require Linux `6.7+`; post-fork requires `unsafe CommandExt::pre_exec` leaf trampoline.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Core Tier 2 Linux confinement inside audited `ade-sandbox-sys` with ABI probing.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** crates calling Linux LSM/BPF syscalls).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
