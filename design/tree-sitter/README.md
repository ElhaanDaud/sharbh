# Tree-sitter

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **MIT** (`0.25–0.27.x`; audit each C grammar license)
* **Language / Stack:** C core (`build.rs`) + **Rust** bindings
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tree-sitter**

---

## Core Concepts & Technical Mechanisms

Incremental CST parsing, queries, highlighting, AST chunking.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C core (`build.rs`) + **Rust** bindings.
* Licensing & supply-chain posture: **MIT** (`0.25–0.27.x`; audit each C grammar license).
* Verdict rationale: Core syntactic parsing inside `ade-editor-core` and `ade-index-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Incremental CST parsing, queries, highlighting, AST chunking.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Core syntactic parsing inside `ade-editor-core` and `ade-index-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (C core (`build.rs`) + **Rust** bindings).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
