# ast-grep-core

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Open-source, **MIT** (`0.51.x` workspace)
* **Language / Stack:** **Rust** library + Tree-sitter
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ast-grep-core`** (`ast-grep/ast-grep`)

---

## Core Concepts & Technical Mechanisms

Structural AST pattern search, lint, and rewrite rules across languages.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** library + Tree-sitter.
* Licensing & supply-chain posture: Open-source, **MIT** (`0.51.x` workspace).
* Verdict rationale: Link MIT `ast-grep-core` inside `ade-sf-worker` for deterministic Tier 0 structural checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Structural AST pattern search, lint, and rewrite rules across languages.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Link MIT `ast-grep-core` inside `ade-sf-worker` for deterministic Tier 0 structural checks.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** library + Tree-sitter).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
