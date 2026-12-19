# AccessKit

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`accesskit`, `accesskit_macos` `NSAccessibility`, `accesskit_unix` `AT-SPI`/D-Bus)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`AccessKit`**

---

## Core Concepts & Technical Mechanisms

Retained OS accessibility tree for custom GPU UIs (VoiceOver/Orca/OS voice). Requires coalesced 10–15 Hz `OSC 133`/`7501`-driven updates to avoid D-Bus saturation.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`accesskit`, `accesskit_macos` `NSAccessibility`, `accesskit_unix` `AT-SPI`/D-Bus).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Mandatory accessibility layer in Sharbh's GPU desktop client.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Retained OS accessibility tree for custom GPU UIs (VoiceOver/Orca/OS voice). Requires coalesced 10–15 Hz `OSC 133`/`7501`-driven updates to avoid D-Bus saturation.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Mandatory accessibility layer in Sharbh's GPU desktop client.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`accesskit`, `accesskit_macos` `NSAccessibility`, `accesskit_unix` `AT-SPI`/D-Bus)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
