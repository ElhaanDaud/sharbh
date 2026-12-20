# `fastembed-rs` (`anush008/fastembed-rs`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [anush008/fastembed-rs](https://github.com/anush008/fastembed-rs) | [docs.rs/fastembed](https://docs.rs/fastembed)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** + **`ort`** (ONNX Runtime) + dense/sparse embeddings + cross-encoder reranking (no Python / PyTorch)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anush008/fastembed-rs` | SPDX `Apache-2.0` | release `v8.0.0` | stars `1,075` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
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

* **Zero-Python local embeddings:** Replaces heavyweight SentenceTransformers/PyTorch sidecars with native Rust + ONNX Runtime (`ort`), producing embeddings synchronously inside worker threads.
* **Hybrid RAG ready:** Outputs dense vectors cleanly for SQLite vector extensions (`sqlite-vec`) alongside **FTS5/BM25** keyword search fused via **Reciprocal Rank Fusion (RRF)**.
* **Quantized small models:** Ships presets for compact `INT8`/FP32 embedding models (`BGE`, `AllMiniLM`, `Nomic`, `Jina`, `MultilingualE5`) that fit comfortably on CPU-only laptops.
* **Cross-encoder reranking:** Scores top-K BM25+vector candidates precisely to boost retrieval relevance before spending precious LLM context tokens.
* **Decoupled from cloud APIs:** Keeps proprietary source code chunks completely on-machine under `AirgapLocal`.

```mermaid
flowchart LR
    Chunks["Merkle-Hashed Code & Doc Chunks"] --> Emb["fastembed-rs v8.0 (ort ONNX Runtime)"]
    Emb --> Vec["srx-index.db (sqlite-vec + FTS5/BM25)"]
    Query["Agent / User Query"] --> Vec
    Vec --> Rrf["RRF Fusion + Optional Reranker"]
    Rrf --> Ctx["Top-K Context Slices (srx-agent)"]
```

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

## How Sharbh Surpasses or Uses This

### What Makes `fastembed-rs` Effective Today

* Mature `Apache-2.0` pure-Rust API (`v8.0.0`) delivering dense, sparse, and reranker models locally via ONNX Runtime with zero Python/PyTorch stack.
* Ideal local privacy companion to Merkle-hashed `srx-index.db` hybrid search.

### How Sharbh Outperforms or Uses It

* **Optional `Foundation` inside lazy `srx-onnx` (`srx-index`):** Wraps `fastembed-rs` behind Sharbh's `EmbeddingEngine` trait (`ADR-0002`, `FF-014`). Pure FTS5/BM25 + `SCIP` + `tree-sitter` PageRank works 100% offline with zero ONNX needed; users opt into local vector/rerank acceleration seamlessly.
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
