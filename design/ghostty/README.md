# Ghostty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zig (`0.17+` pinned toolchain) + C ABI; bundles `simdutf`, Highway, Wuffs
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Ghostty (`libghostty-vt`)** (`ghostty-org/ghostty`)

---

## Core Concepts & Technical Mechanisms

VT parsing/reflow engine (`vt-1.0.2`) with semver C ABI; Kitty graphics and Kitty keyboard protocols.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Zig (`0.17+` pinned toolchain) + C ABI; bundles `simdutf`, Highway, Wuffs.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional C-ABI FFI crate behind a `VtBackend` trait ADR gate inside `ade-pty-shim`; audit bundled C++ helpers in Section 17.2.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: VT parsing/reflow engine (`vt-1.0.2`) with semver C ABI; Kitty graphics and Kitty keyboard protocols.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Optional C-ABI FFI crate behind a `VtBackend` trait ADR gate inside `ade-pty-shim`; audit bundled C++ helpers in Section 17.2.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Zig (`0.17+` pinned toolchain) + C ABI; bundles `simdutf`, Highway, Wuffs).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
