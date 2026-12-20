# Rig (`0xPlaygrounds/rig`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig) | [Rig Official Site](https://rig.rs)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** (`tokio` async, `20+` LLM provider adapters, vector-store traits, optional `wasm32` targets)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rig** (`0xPlaygrounds/rig`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `0xPlaygrounds/rig` | SPDX `MIT` | release `v0.47.2` | stars `9,496` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library crate workspace with runnable examples; no standalone ADE CLI ships. |
| **TUI** | None | Embedders build custom terminal or server UX. |
| **Desktop GUI** | None | Library only. |
| **IDE** | None | No integrated editor, LSP, or diff viewer ships. |
| **Web** | Library | Supports selective `wasm32` targets for edge and browser-side HTTP API calls. |
| **Mobile** | Library | Pure-Rust async crates cross-compile cleanly without Python/Node runtimes. |
| **Tablet** | Library | Same embedded library path. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified Rust gateway (`20+` providers):** Abstracts OpenAI, Anthropic, Cohere, Gemini, Ollama, and custom OpenAI-compatible servers behind common Rust traits (`CompletionModel`, `EmbeddingModel`).
* **Compile-time typed tools:** Converts native Rust structs and `serde`/`schemars` definitions into LLM tool schemas and multi-turn execution loops caught by `rustc`.
* **Pluggable RAG vector adapters:** Integrates external vector-store crates (`Qdrant`, `MongoDB`, `Neo4j`, `LanceDB`, in-memory) via trait extensions.
* **Fast-moving `0.x` cadence:** `v0.47.2` (`9,496` stars, pushed `2026-12-20`) ships frequent minor breaking trait changes.

---

## Core Concepts and Technical Mechanisms

* **Type-safe agent composition:** Defines an `Agent` cleanly as model + preamble + static/dynamic context + typed Rust tools.
* **Multi-turn tool loop abstraction:** Automates request -> tool-call deserialization -> Rust handler execution -> follow-up prompt streaming.
* **Zero-Python single-binary portability:** Compiles into small native binaries or `wasm32` edge targets with `tokio` concurrency and zero GIL bottlenecks.

```mermaid
flowchart LR
    App["Rust Caller"] --> Rig["rig-core (v0.47.2, MIT, tokio)"]
    Rig --> Tools["Typed Rust Tools (serde / schemars)"]
    Rig --> Vec["VectorStoreIndex Trait (RAG)"]
    Rig --> Prov["20+ Providers (OpenAI / Anthropic / Ollama / ...)"]
    Rig --> Loop["Multi-Turn Tool Execution Loop"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `9,496` GitHub stars (`0xPlaygrounds/rig`, release `v0.47.2`, pushed `2026-12-20`).
* **Compile-time and binary overhead:** Enabling broad provider/vector crate features enlarges `Cargo.lock` and incremental compile times (`Unmeasured` exact delta vs. Sharbh's zero-bloat `srx-llm`).
* **Idle RSS vs. `srx-agent`:** Native Rust footprint stays close to `srx-agent` (`<40 MB` target; `Unmeasured` head-to-head).

---

## Security Posture, CVEs, and User Pain Points

* **Zero built-in OS sandbox or `Cedar` gate:** Tool handlers execute inside the caller process with full host permissions unless wrapped externally by the application.
* **No host credential-injecting proxy:** Provider API keys commonly sit inside `std::env` variables inside the same process running agent tool loops.
* **Rapid pre-1.0 API churn:** Jumping through `0.x` releases (`v0.47.2`) forces repeated refactors of core internal traits if depended on directly.
* **No ADE security model:** Lacks `TrustRank x ActionRisk` prompt-injection non-amplification and SQLite spend circuit breakers.

---

## Architectural Trade-offs and Limitations

* **Library-only scope:** Missing CoW Git worktrees, `ChangeId` provenance, `HolisticCheckpoint` manifests, `srx-pty` daemons, and Refinery merge queues.
* **No cache-affinity auth pool:** Lacks sticky prefix pinning, single-flight OAuth refresh, and automatic `429`/`529` multi-account failover (`srx-llm`).
* **External vector-store orientation:** Favors remote RAG connectors over Sharbh's embedded `SQLite FTS5` + `sqlite-vec` + `SCIP` graph.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean idiomatic Rust traits for multi-provider completion, typed `serde` tool calling, and zero-Python deployment.
* Broad community adoption (`9,496` stars) validating Rust as a primary agent runtime language.

### How Sharbh Outperforms or Uses It

* **First-party `MIT` `srx-llm` + `srx-agent`:** Owns minimal, stable internal traits purpose-built for ADEs — adding sticky KV-cache pooling, single-flight OAuth, 5 SQLite circuit breakers, and `llguidance` decoding with zero `0.47.x` churn (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Sandbox + credential isolation:** Keeps bearer keys out of child environments via the `srx-sandbox` host egress proxy, confining every tool invocation behind `Cedar` policies (`ADR-0004`, `ADR-0007`).
* **Full ADE runtime:** Integrates Task DAG IR, `ChangeId` worktrees, `srx-index`, and Refinery merge queues natively (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never expose raw provider API keys inside agent tool-execution processes.
* Never bind core ADE orchestration traits directly to rapid pre-1.0 external SDK churn.
* Never skip `TrustRank` taint tracking or OS sandboxing around agent tool loops.

---

## Primary Sources

* [0xPlaygrounds/rig Repository (`MIT`)](https://github.com/0xPlaygrounds/rig)
* [Rig Official Site](https://rig.rs)
* [adk-rust Dossier](../adk-rust/README.md)

---

## Cross-References

* [adk-rust Dossier](../adk-rust/README.md)
* [Kalosm Dossier](../kalosm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
