# Kalosm (`floneum/floneum`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Open-source, dual **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (built on Candle / `llama.cpp` bindings + SurrealDB)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kalosm** (`floneum/floneum`)

---

## Core Concepts & Technical Mechanisms

Kalosm bundles grammar-constrained local generation, local LLM/audio/vision execution, and local semantic search into a unified local-first Rust AI toolkit.

---

## Architectural Trade-offs & Limitations

* **Heavy monostack coupling:** Pulls Candle, `llama.cpp` bindings, and SurrealDB together, creating heavy compile times and conflicting with Sharbh's SQLite-partitioned stores (`ade-kernel.db`, `ade-index.db`) and C++ FFI exclusion policy.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Strong demonstration of grammar-constrained structured local generation inside pure Rust.

### How Sharbh Outperforms or Uses It
* **Built directly over MIT `llguidance` (~50 µs token masking) inside `ade-llm-worker` (`Supersede`):** Delivers dynamic schema-constrained decoding cleanly alongside `mistral.rs` / `candle` / `baml-bridge` without pulling SurrealDB or C++ `llama.cpp` FFI bindings.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never introduces SurrealDB or monolithic local AI bundle crates alongside Sharbh's disposable workers.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
