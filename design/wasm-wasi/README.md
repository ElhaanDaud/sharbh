# WASM / WASI Component Model (0.2 & 0.3)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** `wasmtime` **Apache-2.0 WITH LLVM-exception**
* **Language / Stack:** `wasmtime 48.0.x` LTS + `ade-wit`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **WASM / WASI Component Model (0.2 & 0.3)**

---

## Core Concepts & Technical Mechanisms

Capability-sandboxed polyglot plugins; WASI 0.3 adds async `stream<T>`/`future<T>`. Pin LTS against monthly churn (`47`–`51`) and Cranelift CVEs.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: `wasmtime 48.0.x` LTS + `ade-wit`.
* Licensing & supply-chain posture: `wasmtime` **Apache-2.0 WITH LLVM-exception**.
* Verdict rationale: Default local plugin runtime inside `ade-wasm-worker` with `fuel` and linear-memory caps.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Capability-sandboxed polyglot plugins; WASI 0.3 adds async `stream<T>`/`future<T>`. Pin LTS against monthly churn (`47`–`51`) and Cranelift CVEs.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default local plugin runtime inside `ade-wasm-worker` with `fuel` and linear-memory caps.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (`wasmtime 48.0.x` LTS + `ade-wit`).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
