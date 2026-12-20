# Kalosm (`floneum/kalosm`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [floneum/kalosm](https://github.com/floneum/kalosm) *(renamed from `floneum/floneum`)* | [Floneum Docs](https://floneum.com)
* **Access & License:** Open-source, dual **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** (`Candle` backend / `llama.cpp` GGUF bindings, `SurrealDB` vector store, Whisper audio, image generation, typed structured parsers)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kalosm** (`floneum/floneum`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `floneum/kalosm` | SPDX `Apache-2.0` | release `kalosm-0.4.0` | stars `2,236` | pushed `2026-11-24` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Rust example binaries for local chat, audio transcription, and RAG demos. |
| **TUI** | None | Library framework rather than a terminal ADE. |
| **Desktop GUI** | Indirect | Companion Floneum visual node-graph editor wraps Kalosm workflows. |
| **IDE** | None | No integrated code editor, LSP, or diff viewer ships. |
| **Web** | None | Native CUDA/Metal/CPU Rust inference; no browser `wasm32` LLM weights. |
| **Mobile** | Library | Rust library compiles selectively for Apple Silicon/Metal targets within RAM limits. |
| **Tablet** | Library | Same Metal library path. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Repository rename:** Upstream repository moved from `floneum/floneum` to `floneum/kalosm` (`kalosm-0.4.0`, `2,236` stars).
* **Type-derived constrained decoding:** Derives structured output grammars straight from Rust structs (`#[derive(Parse)]`) to constrain local token sampling.
* **Bundled multimodal plumbing:** Connects local Whisper audio, `Candle` quantized GGUF LLMs, image models, and embedded `SurrealDB` RAG inside one Rust API.
* **Hardware acceleration flags:** Enables `cuda` and `metal` Cargo features for GPU acceleration alongside CPU fallback.

---

## Core Concepts and Technical Mechanisms

* **Local-first Rust AI meta-framework:** Abstracts text, audio, and vision models behind one pure-Rust async API with zero Python interpreter.
* **`Candle` + GGUF loading:** Downloads and executes quantized single-file weights directly on Metal/CUDA/CPU hardware.
* **Structured Rust parsing:** Masks invalid tokens at decode time so local models emit strongly typed Rust values without fragile regex post-processing.
* **Integrated audio-to-RAG pipeline:** Pipes microphone audio through Whisper -> embeddings -> `SurrealDB` -> local LLM responses in one process.

```mermaid
flowchart LR
    Input["Text / Mic Audio / Image"] --> Kal["kalosm-0.4.0 (Rust, Apache-2.0)"]
    Kal --> Candle["Candle / llama.cpp (GGUF, Metal / CUDA / CPU)"]
    Kal --> Parse["#[derive(Parse)] Constrained Sampling"]
    Kal --> Rag["Embedded SurrealDB Vector Store"]
    Candle --> Out["Typed Rust Structs / Streaming Text"]
    Parse --> Out
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `2,236` GitHub stars (`floneum/kalosm`, release `kalosm-0.4.0`, pushed `2026-11-24`).
* **Decode throughput vs. `mistral.rs`:** `mistral.rs` (`v0.9.5`) adds `PagedAttention`, `ISQ`, and FlashAttention-2 CUDA kernels; exact side-by-side tok/s against `kalosm-0.4.0` remains `Unmeasured` inside Sharbh CI.
* **Idle/embedding RSS:** Bundling `SurrealDB` adds storage footprint relative to Sharbh's SQLite FTS5 + `sqlite-vec` stack (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No ADE sandbox or policy plane:** Library focuses on local inference convenience without `Landlock`/`seccomp`, `Cedar` policies, or egress proxies.
* **`SurrealDB` weight/dependency sprawl:** Pulling a full embedded graph/document DB conflicts with Sharbh's lean single-writer SQLite design.
* **Slower inference optimization pace:** Lags `mistral.rs` on `PagedAttention`, dynamic `ISQ`, chunked prefill, and multi-endpoint OpenAI/Anthropic server parity.

---

## Architectural Trade-offs and Limitations

* **Inference-plus-RAG coupling:** Ties local model plumbing to `SurrealDB` and bespoke parser derives rather than `llguidance` + `SQLite FTS5`.
* **Missing agent kernel primitives:** No worktree DAGs, `ChangeId` provenance, `HolisticCheckpoint` rollbacks, or sequential Refinery merge queues.
* **Pre-1.0 crate churn:** `0.4.x` API surface continues evolving across major releases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Ergonomic pure-Rust local multimodal API combining `Candle`, GGUF loading, Whisper, and type-derived structured decoding with zero Python.

### How Sharbh Outperforms or Uses It

* **`mistral.rs` + `llguidance` (`srx-llm`):** Uses `Foundation` `mistral.rs` (`v0.9.5`, `PagedAttention`, `ISQ`, FlashAttention-2) plus `llguidance` (`MIT`) for faster structured decoding and unified OpenAI/Anthropic wire parity (`ADR-0001`, `ADR-0005`, `FF-LLM-001`).
* **SQLite-first memory (`srx-index`):** Replaces `SurrealDB` with single-writer `SQLite FTS5` + `sqlite-vec` + `fastembed-rs` RRF (`k=60`) (`ADR-0002`, `ADR-0003`).
* **Resource Lease Broker + `srx-sandbox`:** Arbitrates Metal/CUDA VRAM across compiles and inference with strict offline `Airgap-Local` isolation (`ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never couple local inference engines to heavy embedded database dependencies like `SurrealDB`.
* Never skip `PagedAttention` or `llguidance` CFG masking when serving concurrent multi-agent tasks.
* Never treat a local LLM convenience crate as a complete sandboxed ADE kernel.

---

## Primary Sources

* [floneum/kalosm Repository (`Apache-2.0`)](https://github.com/floneum/kalosm)
* [Floneum / Kalosm Documentation](https://floneum.com)
* [mistral.rs Dossier](../mistral-rs/README.md)

---

## Cross-References

* [mistral.rs Dossier](../mistral-rs/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [Rig Dossier](../rig/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
