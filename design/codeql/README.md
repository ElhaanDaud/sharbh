# CodeQL

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** Queries **MIT**; **CLI/engine Proprietary**
* **Language / Stack:** QL + closed engine
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CodeQL** (`github/codeql`)

---

## Core Concepts & Technical Mechanisms

Free automated CI/CD applies only to OSI-approved OSS repos hosted on GitHub.com (commercial/private repos require GitHub Advanced Security).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: QL + closed engine.
* Licensing & supply-chain posture: Queries **MIT**; **CLI/engine Proprietary**.
* Verdict rationale: Restricted license blocks unrestricted private local scans.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: Free automated CI/CD applies only to OSI-approved OSS repos hosted on GitHub.com (commercial/private repos require GitHub Advanced Security).

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Restricted license blocks unrestricted private local scans.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (Queries **MIT**; **CLI/engine Proprietary**; QL + closed engine).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
