# Kalosm (`floneum/kalosm`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [floneum/kalosm](https://github.com/floneum/kalosm) *(renamed from `floneum/floneum`)* | [Floneum Docs](https://floneum.com)
* **Access & License:** Open-source, dual **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** (`Candle` backend / `llama.cpp` GGUF bindings, `SurrealDB` vector store, Whisper audio, image generation, typed structured parsers)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kalosm** (`floneum/floneum`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `floneum/kalosm` | SPDX `Apache-2.0` | release `kalosm-0.4.0` | stars `2,236` | pushed `2026-11-24` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Rust example binaries for local chat, audio transcription, and RAG demos. |
| **TUI** | None | Library framework rather than a terminal ADE. |
| **Desktop GUI** | Partial | Companion Floneum visual node-graph editor wraps Kalosm workflows. |
| **IDE** | None | No integrated code editor, LSP, or diff viewer ships. |
| **Web** | None | Native CUDA/Metal/CPU Rust inference; no browser `wasm32` LLM weights. |
| **Mobile** | Library | Rust library compiles selectively for Apple Silicon/Metal targets within RAM limits. |
| **Tablet** | Library | Same Metal library path. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Repository rename:** Upstream repository moved from `floneum/floneum` to `floneum/kalosm` (`kalosm-0.4.0`, `2,236` stars).
* **Type-derived constrained decoding:** Derives structured output grammars straight from Rust structs (`#[derive(Parse)]`) to constrain local token sampling.
* **Bundled multimodal plumbing:** Connects local Whisper audio, `Candle` quantized GGUF LLMs, image models, and embedded `SurrealDB` RAG.
* **Hardware acceleration flags:** Enables `cuda` and `metal` Cargo features for GPU acceleration alongside CPU fallback.

---

## Core Concepts & Technical Mechanisms

* **Local-first Rust AI meta-framework:** Abstracts text, audio, and vision models behind one async Rust API with zero Python interpreter.
* **`Candle` + GGUF loading:** Downloads and runs quantized single-file weights directly on `Metal`, `CUDA`, or CPU hardware.
* **Structured Rust parsing (`#[derive(Parse)]`):** Masks invalid tokens at decode time so local models emit typed Rust values directly.
* **Integrated audio-to-RAG pipeline:** Pipes microphone audio through `Whisper`, embeddings, `SurrealDB`, and local LLM responses inside one process.
* **Single-crate ergonomics:** Bundles model download, tokenization, caching, and streaming behind unified Rust traits.
* **Visual node-graph companion:** Feeds the external Floneum desktop canvas for no-code local workflow experiments.
* **Cargo feature selection:** Toggles `cuda`, `metal`, and modality sub-crates to trim unused backends during compilation.
* **Embedded `SurrealDB` coupling:** Uses `SurrealDB` for local vector storage rather than lightweight `SQLite FTS5` + `sqlite-vec`.
* **Optimization lag vs. `mistral.rs`:** Lacks `PagedAttention`, dynamic `ISQ`, and FlashAttention-2 CUDA kernel parity reported in `mistral.rs` (`v0.9.5`).
* **Library-only scope:** Omits OS sandboxing, `Cedar` policies, worktree DAGs, and multi-agent resource lease arbitration.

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

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Repo rename (`floneum` -> `kalosm`)** | Moved library core under `floneum/kalosm` separate from visual node editor. | Clarified Rust SDK packaging vs. desktop workflow UI. |
| **`kalosm-0.4.0` (pushed `2026-11-24`)** | Current verified release (`2,236` stars) covering text, Whisper, images, and `SurrealDB`. | Solid local-first ergonomics alongside ongoing pre-1.0 API changes. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Cargo Feature | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `cuda` / `metal` | Cargo features | Selects GPU acceleration backends for `Candle` / `llama.cpp` inference. |
| `#[derive(Parse)]` | Rust macro | Compiles struct definitions into token-sampling constraints. |
| `SurrealDB` store path | Runtime | Configures local embedded vector storage for RAG pipelines. |
| **Keybindings / ADE schema** | None | Library crate ships no editor keymaps or daemon policy schemas. |

---

## Developer Workflow Analysis

1. **Enable modality features:** Developer picks text, audio, image, and GPU Cargo features in `Cargo.toml`.
2. **Load quantized GGUF model:** Runtime fetches weights and initializes `Candle` or `llama.cpp` on `Metal`, `CUDA`, or CPU.
3. **Define typed output struct:** Author annotates structs with `#[derive(Parse)]` to constrain generation.
4. **Index local documents:** Application inserts embeddings into embedded `SurrealDB` for retrieval.
5. **Stream local results:** Code consumes typed Rust values or streaming text without leaving the native binary.

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `2,236` GitHub stars (`floneum/kalosm`, release `kalosm-0.4.0`, pushed `2026-11-24`).
* **Decode throughput vs. `mistral.rs`:** `mistral.rs` (`v0.9.5`) adds `PagedAttention`, `ISQ`, and FlashAttention-2 CUDA kernels; exact tok/s deltas remain `Unmeasured` in Sharbh CI.
* **Idle and embedding RSS:** Bundling `SurrealDB` adds storage footprint relative to `SQLite FTS5` + `sqlite-vec` (`Unmeasured`).
* **Voice latency:** End-to-end Whisper-to-LLM response latency remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No ADE sandbox or policy plane:** Focuses on local inference convenience without `Landlock`, `seccomp`, `Cedar`, or egress proxies.
* **`SurrealDB` dependency weight:** Embedding a full document/graph database widens build time and audit surface beyond lean single-writer SQLite.
* **Inference optimization gap:** Trails `mistral.rs` on `PagedAttention`, dynamic `ISQ`, chunked prefill, and OpenAI/Anthropic server parity.
* **Uncontrolled GPU memory contention:** Lacks a resource lease broker to coordinate VRAM between local models and Rust builds.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Zero-Python local multimodal Rust API; `#[derive(Parse)]` structured sampling; `Candle`/GGUF portability; permissive licensing. |
| **Weaknesses** | Heavy embedded `SurrealDB` coupling; lags `mistral.rs` on `PagedAttention` and `ISQ`; no sandbox, `Cedar`, or multi-agent server parity; pre-1.0 churn. |
| **Opportunities** | Developers want offline local text, audio, and structured output inside one native binary. |
| **Threats** | Dedicated inference engines (`mistral.rs`) plus `llguidance` and SQLite-first indexes (`srx-index`) outperform bundled meta-frameworks. |

### Strategic Takeaways

* Replicate zero-Python local model ergonomics via `Foundation` `mistral.rs` + `llguidance` behind Sharbh traits.
* Keep vector indexing decoupled inside single-writer `SQLite FTS5` + `sqlite-vec` instead of embedding `SurrealDB`.

---

## Competitive Positioning and TCO

| Option | License & Scope | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **`kalosm-0.4.0`** | Dual `MIT OR Apache-2.0` (SPDX `Apache-2.0`) | Bundles `SurrealDB` + `Candle`; `Unmeasured` RSS; strong offline local weights | Zero license fee; `SurrealDB` & `0.4.x` API coupling |
| **`mistral.rs` (`v0.9.5`)** | Permissive OSS inference engine | `PagedAttention`, `ISQ`, FlashAttention-2; full offline `Airgap-Local` | Zero license fee; focused wire-parity engine |
| **Sharbh (`srx-llm` + `srx-index`)** | Pure-Rust **`MIT`** ADE stack | `SQLite FTS5` + `sqlite-vec` + `mistral.rs`; VRAM lease broker | Zero license fee; clean trait boundaries avoid lock-in |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Local-first Rust developer** | Run GGUF LLMs and Whisper offline without Python or Docker. | Low switching cost: move structured outputs from `#[derive(Parse)]` to `schemars` + `llguidance`. |
| **Voice-enabled ADE builder** | Chain microphone transcription directly into local agent commands. | Moderate migration friction if data already lives in embedded `SurrealDB`; export to `SQLite FTS5`. |
| **Performance engineer** | Maximize tok/s and batch concurrent agents inside fixed GPU VRAM. | High incentive to migrate off `kalosm` toward `mistral.rs` `PagedAttention` + Resource Lease Broker. |

---

## STRIDE Threat Model

| Threat | Mechanism in Kalosm | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Auto-downloaded model weights need strict hash pinning for offline integrity. | Verify model artifacts via offline SHA-256 receipts in `srx-llm`. |
| **Tampering** | Retrieved `SurrealDB` RAG text can inject untrusted prompt instructions. | Apply `TrustRank` taint tags inside `srx-index` before prompt assembly. |
| **Repudiation** | Local convenience demos emit no `ChangeId` provenance logs. | Bind inference-driven edits to `ChangeId` worktree checkpoints. |
| **Information Disclosure** | Local voice/text stores persist unencrypted user transcripts if unguarded. | Enforce workspace-scoped encrypted storage and `Airgap-Local` defaults. |
| **Denial of Service** | Concurrent builds plus GGUF inference can trigger GPU/RAM OOM crashes. | Schedule GPU/RAM access through the Sharbh Resource Lease Broker. |
| **Elevation of Privilege** | Example runners execute host Rust code without OS confinement. | Run agent tool steps exclusively inside `srx-sandbox` + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **VRAM exhaustion under concurrent tasks** | High | High | OOM / lease timeout | Arbitrate `Metal`/`CUDA` VRAM via Resource Lease Broker. |
| **Slow decode with concurrent agents** | Medium | High | tok/s telemetry | Use `mistral.rs` `PagedAttention` and dynamic `ISQ` in `srx-llm`. |
| **`SurrealDB` schema/upgrade breakage** | Medium | Medium | Migration error | Replace `SurrealDB` with single-writer `SQLite FTS5` + `sqlite-vec`. |
| **Unverified model weight download** | High | Low | Digest mismatch | Pin local model digests inside `Airgap-Local` manifests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust application builders who want zero-Python local text, Whisper audio, image generation, and RAG pipelines inside one crate workspace. |
| **Positioning & Messaging** | Ergonomic local-first Rust AI meta-framework (`kalosm-0.4.0`) that pairs `Candle`/GGUF inference, `#[derive(Parse)]` constrained decoding, and embedded `SurrealDB`. |
| **Distribution & Acquisition Channels** | `crates.io` and GitHub (`floneum/kalosm`, `2,236` stars), Floneum documentation (`floneum.com`), example binaries, and the Floneum visual node-graph companion. |
| **Pricing, Packaging & Monetization** | Free open-source Rust crate (dual `MIT OR Apache-2.0`, GitHub SPDX `Apache-2.0`). Commercial pricing or hosted services remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Cargo-first developer adoption: add `kalosm` with `cuda` or `metal` features, annotate output structs with `#[derive(Parse)]`, and index local docs into `SurrealDB`. |
| **Ecosystem, Partnerships & Moats** | Unified async multimodal traits (`Candle`, `llama.cpp`, Whisper, `SurrealDB`) and macro-driven structured parsing lower early prototype friction for Rust teams. |
| **Retention, Expansion & Risks** | Coupling to `#[derive(Parse)]` and `SurrealDB` schemas creates lock-in. Risks include `PagedAttention`/`ISQ` lag vs. `mistral.rs`, VRAM OOMs, and `0.4.x` API churn. |

### Sharbh Counter-GTM Playbook

* Target Rust AI builders hit by `kalosm` VRAM contention during concurrent builds, `SurrealDB` compile weight, or throughput bottlenecks from absent `PagedAttention` and `ISQ`.
* Migrate `#[derive(Parse)]` grammars to `schemars` plus `llguidance` inside `srx-llm` (`Foundation` `mistral.rs`, `ADR-0001`, `ADR-0005`, `FF-LLM-001`). Export `SurrealDB` data to `SQLite FTS5` + `sqlite-vec` (`srx-index`, `ADR-0002`, `ADR-0003`), and arbitrate GPUs via Resource Lease Broker (`ADR-0004`, `ADR-0006`).
* Counter-message on composable ADE readiness: decoupled `SQLite` indexing, `TrustRank` taint tags, `ChangeId` provenance, and `srx-sandbox` + `Cedar` isolation beat bundled meta-framework crates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Ergonomic pure-Rust local multimodal API combining `Candle`, GGUF loading, Whisper, and type-derived structured decoding with zero Python.

### How Sharbh Outperforms or Uses It

* **`mistral.rs` + `llguidance` (`srx-llm`):** Wraps `Foundation` `mistral.rs` (`v0.9.5`, `PagedAttention`, `ISQ`, FlashAttention-2) plus `llguidance` (`MIT`) for faster structured decoding and unified OpenAI/Anthropic wire parity (`ADR-0001`, `ADR-0005`, `FF-LLM-001`).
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
