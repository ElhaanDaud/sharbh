# psychoscript

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT**
* **Language / Stack:** Confined resumable JS/bytecode runtime (Rust `rune-psychoscript` + JS)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`psychoscript`** (`anomalyco/psychoscript`)

---

## Core Concepts & Technical Mechanisms

Sandboxed execution of model-generated code against schema-described tools with zero ambient OS access.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Confined resumable JS/bytecode runtime (Rust `rune-psychoscript` + JS).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Candidate sandboxed PTC / Code Mode runtime alongside `WASI 0.3` (never sole security boundary).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Sandboxed execution of model-generated code against schema-described tools with zero ambient OS access.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Candidate sandboxed PTC / Code Mode runtime alongside `WASI 0.3` (never sole security boundary).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Confined resumable JS/bytecode runtime (Rust `rune-psychoscript` + JS)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
