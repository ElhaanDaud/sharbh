# Claude Agent SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **Proprietary** bundled binary
* **Language / Stack:** TS / Python wrapping closed CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Agent SDK**

---

## Core Concepts & Technical Mechanisms

Managed Claude agent harness.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS / Python wrapping closed CLI.
* Licensing & supply-chain posture: **Proprietary** bundled binary.
* Verdict rationale: Proprietary runtime; optional ACP escape hatch in Section 4.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: Managed Claude agent harness.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Proprietary runtime; optional ACP escape hatch in Section 4.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**Proprietary** bundled binary; TS / Python wrapping closed CLI).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
