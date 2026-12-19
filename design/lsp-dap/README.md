# LSP & DAP

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** Open specs (**MIT** / `CC-BY`)
* **Language / Stack:** JSON-RPC stdio/pipe
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **LSP & DAP**

---

## Core Concepts & Technical Mechanisms

Compiler-accurate intelligence (LSP) and debugging (DAP). 400 MB–2 GB RAM per LSP; bind per worktree with LRU eviction.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: JSON-RPC stdio/pipe.
* Licensing & supply-chain posture: Open specs (**MIT** / `CC-BY`).
* Verdict rationale: Primary code-intelligence and debugger protocols managed by `ade-index-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Compiler-accurate intelligence (LSP) and debugging (DAP). 400 MB–2 GB RAM per LSP; bind per worktree with LRU eviction.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Primary code-intelligence and debugger protocols managed by `ade-index-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (JSON-RPC stdio/pipe).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
