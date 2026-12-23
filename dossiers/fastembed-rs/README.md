# `fastembed-rs` (`anush008/fastembed-rs`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [anush008/fastembed-rs](https://github.com/anush008/fastembed-rs) | [docs.rs/fastembed](https://docs.rs/fastembed)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** + **`ort`** (ONNX Runtime) + dense/sparse embeddings + cross-encoder reranking (no Python / PyTorch)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anush008/fastembed-rs` | SPDX `Apache-2.0` | release `v8.0.0` | stars `1,076` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Embeddable Rust crate powering local indexing and RAG pipelines. |
| **TUI** | Library | Runs offline behind `srx-index` search queries. |
| **Desktop GUI** | Library | CPU/GPU local embedding inside `srx-onnx` worker processes. |
| **IDE** | Library | Powers local hybrid BM25 + vector + RRF code/doc retrieval without cloud uploads. |
| **Web** | None | Native `ort` ONNX Runtime crate; not `wasm32` focused. |
| **Mobile** | Partial | Runs compact quantized ONNX models where `ort` targets exist. |
| **Tablet** | Partial | Same as mobile. |
| **TV** | None | Indexing library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Model cache override:** Configurable local cache directory avoids re-downloading ONNX weights across worktrees or CI containers.
* **Dense + sparse + rerank:** Supports dense text/code embeddings, sparse lexical-neural embeddings (SPLADE-style), and cross-encoder rerankers under one Rust API (`v8.0.0`).
* **Execution provider toggles:** Selects CPU, CUDA, CoreML, DirectML, or OpenVINO via `ort` features.

---

## Core Concepts and Technical Mechanisms

* **Zero-Python ONNX pipeline:** Replaces `SentenceTransformers` and `PyTorch` sidecars with native Rust plus `ort` (`ONNX Runtime`) inside worker threads.
* **Unified embedding APIs:** Exposes `TextEmbedding`, `SparseTextEmbedding`, and `TextRerank` under one `Apache-2.0` crate API (`v8.0.0`).
* **Dense vector generation:** Encodes text and code chunks into fixed-width `f32` vectors via `EmbeddingModel` presets (`BGE`, `AllMiniLM`, `Nomic`, `Jina`, `MultilingualE5`).
* **Sparse neural expansion:** Computes `SPLADE` token-weight maps (`SparseEmbedding`) to capture lexical term importance beyond raw keyword stems.
* **Cross-encoder reranking:** Scores query-document pairs jointly through `TextRerank` and `RerankInitOptions` to refine top-K candidates before LLM context assembly.
* **Quantized model presets:** Ships `INT8` and `FP32` ONNX weights that keep inference fast on commodity `CPU` hardware.
* **Execution provider dispatch:** Selects `CPU`, `CUDA`, `CoreML`, `DirectML`, or `OpenVINO` backends via `ort` Cargo features and `ExecutionProviderDispatch`.
* **Deterministic model cache:** Stores downloaded `.onnx` graphs and `tokenizer.json` files under a configurable cache directory via `InitOptions`.
* **Batched chunk encoding:** Processes chunk slices in batches (`embed`) to amortize `ort` session dispatch across files.
* **Hybrid RAG output:** Feeds dense vectors directly into `sqlite-vec` alongside `FTS5` and `BM25` scores fused via Reciprocal Rank Fusion (`RRF`).
* **Offline build boundary:** Isolates `ort` `load-dynamic` linkage outside `srxd` so air-gapped environments fall back cleanly to `SCIP` and `tree-sitter`.
* **Air-gapped privacy posture:** Keeps proprietary repository chunks strictly on-machine inside `srx-onnx` under `AirgapLocal` with zero cloud calls.

```mermaid
flowchart LR
    Chunks["Merkle-Hashed Code & Doc Chunks"] --> Emb["fastembed-rs v8.0 (ort ONNX Runtime)"]
    Emb --> Vec["srx-index.db (sqlite-vec + FTS5/BM25)"]
    Query["Agent / User Query"] --> Vec
    Vec --> Rrf["RRF Fusion + Optional Reranker"]
    Rrf --> Ctx["Top-K Context Slices (srx-agent)"]
```

---

## Release Notes and Feature Evolution

* **`v8.0.0` (verified `2026-12-17`, `1,075` stars):** Unifies dense text/code embeddings, sparse SPLADE-style vectors, and cross-encoder reranking under one `Apache-2.0` Rust API.
* **Quantized small-model presets:** Adds `INT8` and `FP32` options for `BGE`, `AllMiniLM`, `Nomic`, `Jina`, and `MultilingualE5` models suited to CPU laptops.
* **ONNX Runtime provider forwarding:** Delegates CPU, CUDA, CoreML, DirectML, and OpenVINO selection to underlying `ort` feature flags.
* **Rapid major SemVer cadence:** Iterates rapidly through `v8.0.0`, requiring isolation behind a stable internal trait boundary.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Model preset (`BGE`/`AllMiniLM`/`Nomic`/`Jina`/`MultilingualE5`) | Runtime config | Picks dense, sparse, or reranker ONNX model | `.srx/index.yaml` `embedding_model` |
| Local cache directory override | Runtime config | Stores downloaded ONNX weights outside project tree | Pinned Sharbh cache path with SHA-256 check |
| `ort` execution provider flags | Cargo build | Selects CPU, CUDA, CoreML, DirectML, or OpenVINO | Inherited from single `srx-onnx` pin |
| Quantization mode (`INT8` / `FP32`) | Model option | Shrinks RAM and boosts CPU throughput | `INT8` default inside `srx-onnx` |
| Hybrid retrieval fusion (`FTS5` + `sqlite-vec`) | Query stage | Combines BM25 keyword and vector hits via RRF | `srx-index` pure-FTS5 fallback when offline |

---

## Developer Workflow Analysis

1. **Zero-ONNX fallback start:** `srx-index` runs `FTS5`/`BM25`, `SCIP`, and `tree-sitter` PageRank out of the box with no weights downloaded.
2. **Opt-in local vector index:** Developers enable local embeddings once; `srx-onnx` verifies model SHA-256 digests and indexes Merkle-changed chunks.
3. **Cross-encoder reranking:** Queries fuse keyword and vector hits via RRF, then rerank top-K slices locally before spending LLM context tokens.
4. **Memory release:** After indexing finishes, `ResourceLeaseBroker` terminates the lazy `srx-onnx` worker to free RAM.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `1,075` GitHub stars (`anush008/fastembed-rs`, `v8.0.0`, pushed `2026-12-17`).
* **Throughput and RSS:** Exact chunks/sec indexing speed, reranker latency, and ONNX Runtime peak RSS inside `srx-onnx` remain `Unmeasured` until Checkpoint `0B`/`0C` benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Executes local ONNX Runtime over model weights and text chunks. Isolate inside disposable `srx-onnx` worker processes so native C++ ONNX Runtime bugs never crash `srxd`. Verify fetched Hugging Face ONNX weights with SHA-256 digests.
* **CVEs and advisories:** No major NVD CVE entries disclosed directly for `anush008/fastembed-rs` as of `2026-12-20`; track bundled **`ort` / ONNX Runtime** advisories via non-Cargo SBOM gates.
* **ONNX Runtime download/linking friction (pain point):** `ort` dynamic library downloads during `cargo build` break offline builds unless pre-staged or feature-gated.
* **Major-version API churn (pain point):** Rapid major bumps through `v8.0.0` require wrapping behind a stable Sharbh trait (`EmbeddingEngine`).

---

## Architectural Trade-offs and Limitations

* **Heavy `ort` / C++ runtime:** Must *never* link into minimal `<50 MB` `srxd` — keep strictly inside lazy `srx-onnx` workers.
* **Build-time network download trap:** Default `ort` setup can hit the network during compilation; Sharbh must enforce offline vendored/system `ort` or clean fallback to pure FTS5/BM25 + `SCIP` + `tree-sitter`.
* **External model weights:** Weights carry their own licenses and must stay outside Sharbh release archives.
* **Rapid major SemVer cadence:** Pin versions tightly behind an internal trait wall.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-Python `Apache-2.0` Rust API (`v8.0.0`); combines dense embeddings, sparse vectors, and cross-encoder rerankers; `INT8` presets fit commodity CPUs; keeps proprietary code local under `AirgapLocal`. |
| **Weaknesses** | Depends on C++ `ort` / ONNX Runtime (cannot link into `<50 MB` `srxd`); rapid major SemVer churn through `v8.0.0`; default `ort` build can trigger network downloads. |
| **Opportunities** | Pairs directly with `sqlite-vec` and `FTS5`/`BM25` inside `srx-index.db` for private hybrid code retrieval with zero cloud embedding spend. |
| **Threats** | `ort` `build.rs` download failures in air-gapped CI; pure-Rust `candle` embedders reducing ONNX needs; unverified external Hugging Face weight licenses. |

### Strategic Takeaways

* **SO:** Run `fastembed-rs` inside lazy `srx-onnx` to boost `srx-index` recall without Python or cloud APIs.
* **WO:** Keep pure `FTS5`/`BM25` + `SCIP` + `tree-sitter` working with zero weights so first-run UX never waits on model downloads.
* **ST:** Pin `fastembed-rs` and `ort` behind `EmbeddingEngine` (`ADR-0002`) to absorb `v8.x` breaking changes in one crate.
* **WT:** Verify SHA-256 digests and license metadata for every downloaded ONNX weight before caching.

---

## Competitive Positioning and TCO

| Dimension | `fastembed-rs` (`v8.0.0`) | Alternatives (`SentenceTransformers`, Cloud Embed APIs, `FTS5`-only) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0`); local compute only | Cloud APIs bill per token; Python adds venv cost | Zero per-token fee; local opt-in |
| **Idle Footprint** | `Unmeasured` worker RSS; `0 MB` when evicted | Python sidecar heavy; `FTS5`-only minimal | `<50 MB` `srxd`; lazy `srx-onnx` worker |
| **Offline / Air-Gap** | Full once weights and `ort` are pre-staged | Cloud APIs fail offline; `FTS5` always offline | `AirgapLocal` with `FTS5` default |
| **Extensibility** | Dense, sparse, and cross-encoder rerankers | Cloud APIs vary; `FTS5` keyword-only | Unified `EmbeddingEngine` trait (`FF-014`) |
| **Governance / License** | `Apache-2.0` crate; separate weight licenses | Cloud SaaS terms send code off-device | `MIT` core + digest-pinned weights |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Privacy-Focused Developer** | Search code semantically without cloud uploads | Cloud embedding APIs leak repo chunks | Low; index rebuilds locally via Merkle hashes | `AirgapLocal` local `sqlite-vec` + `FTS5` |
| **Python-Free Rust Team** | Embed and rerank chunks inside native binaries | SentenceTransformers needs PyTorch sidecars | Low behind `EmbeddingEngine` trait | Single `srx-onnx` Rust worker |
| **Enterprise CI Maintainer** | Build offline search indexes reproducibly | Hidden `ort` downloads and `v8.x` API churn | Low when pinned in one crate | Offline `load-dynamic` + pure-FTS5 fallback |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Substituted embedding model file in cache | SHA-256 digest pin verified before load | Host filesystem tampering |
| **Tampering** | Malicious `.onnx` graph or repo chunks | Digest check + isolated `srx-onnx` worker | Upstream model-hub compromise |
| **Repudiation** | Unrecorded embedding model changes skewing recall | Store model hash/version in `srx-index.db` | Manual external re-index scripts |
| **Information Disclosure** | Source code sent to remote embedding endpoints | Strictly local inference; zero cloud calls | Local swap/cache files on disk |
| **Denial of Service** | Massive repo flood saturates CPU/RAM during embed | Merkle incremental delta + `ResourceLeaseBroker` | Long initial index on huge monorepos |
| **Elevation of Privilege** | Native C++ ONNX Runtime parsing flaw | Disposable low-privilege worker process | Kernel bug if OS sandbox bypassed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Model weight download blocked offline** | Low | High | Vector lane unavailable | Missing cache / checksum check | Fall back cleanly to `FTS5`/`BM25` + `SCIP` |
| **Breaking major version bump (`v9+`)** | Medium | High | `srx-onnx` compile | Cargo lock + CI build | Isolate update behind `EmbeddingEngine` |
| **Stale vectors after model swap** | Medium | Medium | Degraded search ranking | Model hash mismatch in DB header | Rebuild changed table from Merkle index |
| **ONNX worker crash on large file** | Medium | Low | Current indexing batch | Worker exit code + timeout | Restart worker; skip oversized chunk |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust application builders, local RAG infrastructure engineers, and privacy-focused ADE maintainers who want native dense, sparse, and cross-encoder reranking models without Python or PyTorch. |
| **Positioning & Messaging** | Positions `fastembed-rs` (`anush008/fastembed-rs`, `v8.0.0`) as a fast, zero-Python `Apache-2.0` Rust embedding crate powered by `ort` (ONNX Runtime) with `INT8` presets for commodity CPUs. |
| **Distribution & Acquisition Channels** | Distributes via `crates.io` (`fastembed`), `docs.rs/fastembed`, and GitHub (`1,076` stars, pushed `2026-12-17`), reinforced by Qdrant ecosystem visibility. |
| **Pricing, Packaging & Monetization** | Ships completely free under `Apache-2.0` (`$0`); users incur local compute and storage costs only, while downloaded ONNX model weights carry separate third-party Hugging Face licenses. |
| **Sales Motion & Adoption Loop** | Library-led developer adoption: add `fastembed` in `Cargo.toml`, pick `BGE`, `AllMiniLM`, `Nomic`, `Jina`, or `MultilingualE5` presets, and feed `sqlite-vec` plus `FTS5`/`BM25` hybrid search. |
| **Ecosystem, Partnerships & Moats** | Abstracts `ort` execution providers (`CPU`, `CUDA`, `CoreML`, `DirectML`, `OpenVINO`) and unifies dense, SPLADE sparse, and reranker models behind one idiomatic Rust crate API. |
| **Retention, Expansion & Risks** | Rapid SemVer churn (`v8.0.0`), `ort` `build.rs` network downloads in air-gapped CI, and heavy C++ ONNX Runtime RSS push teams toward `candle` or `FTS5`. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Adopt `fastembed-rs` as an `Apache-2.0` `Foundation` crate inside lazy `srx-onnx` workers behind `EmbeddingEngine` (`ADR-0002`, `FF-014`) with `NOTICE` attribution.
* **Permissive fork & fallback hedge:** Keep `srx-index` 100% operational offline on `FTS5`/`BM25`, `SCIP`, and `tree-sitter` PageRank without weights. Verify SHA-256 digests on opt-in and isolate `v8.x`/`ort` churn in one crate.
* **Boundary messaging:** Wrap `fastembed-rs` outside `<50 MB` `srxd` instead of an early fork. `ResourceLeaseBroker` then evicts heavy ONNX Runtime RAM right after indexing.

---

## How Sharbh Surpasses or Uses This

### What Makes `fastembed-rs` Effective Today

* Mature `Apache-2.0` pure-Rust API (`v8.0.0`) delivering dense, sparse, and reranker models locally via ONNX Runtime with zero Python/PyTorch stack.
* Ideal local privacy companion to Merkle-hashed `srx-index.db` hybrid search.

### How Sharbh Outperforms or Uses It

* **Optional `Foundation` inside lazy `srx-onnx` (`srx-index`):** Wraps `fastembed-rs` behind Sharbh's `EmbeddingEngine` trait (`ADR-0002`, `FF-014`). Pure FTS5/BM25 + `SCIP` + `tree-sitter` PageRank works 100% offline with zero ONNX needed; users opt into local vector/rerank acceleration cleanly.
* **Digest-pinned weight cache:** Verifies SHA-256 digests and weight licenses before loading any model into user cache. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking C++ ONNX Runtime into the core `<50 MB` `srxd` daemon.
* Uploading private repository chunks to third-party cloud embedding APIs by default.
* Breaking offline builds with hidden `build.rs` downloads.

---

## Primary Sources

* [fastembed-rs GitHub Repository](https://github.com/anush008/fastembed-rs)
* [fastembed-rs Crate Docs](https://docs.rs/fastembed)
* [fastembed-rs Releases (`v8.0.0`)](https://github.com/anush008/fastembed-rs/releases)
* [ort (ONNX Runtime Rust Bindings)](https://github.com/pykeio/ort)

---

## Cross-References

* [Local Hybrid BM25 + Vector + RRF Dossier](../local-hybrid-bm25-vector-rrf/README.md)
* [ort Dossier](../ort/README.md)
* [Cursor Dossier](../cursor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
