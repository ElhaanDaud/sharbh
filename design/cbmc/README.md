# CBMC

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **`BSD-4-Clause`** (advertising clause)
* **Language / Stack:** C++ (CPROVER)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CBMC** (`diffblue/cbmc`)

---

## Core Concepts & Technical Mechanisms

Direct C/C++ bounded model checking.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++ (CPROVER).
* Licensing & supply-chain posture: **`BSD-4-Clause`** (advertising clause).
* Verdict rationale: BSD-4-Clause advertising clause fails strict allowlist (external only via user-installed Kani).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: Direct C/C++ bounded model checking.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** BSD-4-Clause advertising clause fails strict allowlist (external only via user-installed Kani).
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**`BSD-4-Clause`** (advertising clause); C++ (CPROVER)).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
