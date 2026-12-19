# bacon

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **AGPL-3.0**
* **Language / Stack:** Rust TUI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`bacon`** (`Canop/bacon`)

---

## Core Concepts & Technical Mechanisms

Continuous `cargo check` watcher.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust TUI.
* Licensing & supply-chain posture: **AGPL-3.0**.
* Verdict rationale: AGPL-3.0 copyleft; replaced by native `cargo check --message-format=json` watcher.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: Continuous `cargo check` watcher.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** AGPL-3.0 copyleft; replaced by native `cargo check --message-format=json` watcher.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**AGPL-3.0**; Rust TUI).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
