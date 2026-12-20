# fastembed-rs

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [anush008/fastembed-rs](https://github.com/anush008/fastembed-rs)
* **Access & License:** **Apache-2.0** (`v4.0.0` and later; earlier `v3.x` versions were **MIT**)
* **Language / Stack:** **Rust** (`fastembed` crate wrapping `ort`, Hugging Face `tokenizers`, and `rayon` parallel CPU batching)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`fastembed-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anush008/fastembed-rs` | SPDX `Apache-2.0` | release `v8.0.0` | stars `1,075` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`fastembed-rs` (`Anush008/fastembed-rs`, crates.io package `fastembed`) supplies Python-free, PyTorch-free local ONNX inference for retrieval and ranking workloads:

* **Dense and sparse text embeddings:** Generates vector embeddings locally on CPU (parallelized via `rayon`) or accelerated `ort` execution providers for semantic code/docs search and memory retrieval.
* **Image embeddings:** Optional multimodal embedding support for screenshot/design retrieval flows.
* **Cross-encoder reranking:** Scores retrieved candidate chunks against the active query with higher precision than bi-encoder cosine similarity alone, keeping context windows compact before prompting coding LLMs.
* **Tokenizer integration:** Uses Hugging Face `tokenizers` directly in Rust to eliminate external Python preprocessing servers.

---

## Architectural Trade-offs & Limitations

* **ONNX Runtime dependency:** Inherits `ort`'s native library provisioning, version alignment (`api-*` flags), and platform execution-provider packaging concerns. If `srx-index` and `srx-voice` pin incompatible `ort` versions, binary builds fail or link duplicate runtimes.
* **First-run model downloads:** Default constructors download ONNX weights from Hugging Face Hub at runtime; air-gapped or reproducible environments require explicit offline cache configuration and pre-warmed SHA-256-verified weight directories.
* **Model weight licenses:** Crate code is **Apache-2.0** (`v4.0+`), while individual downloaded embedding/reranker models carry separate licenses (`MIT`, `Apache-2.0`, etc.) tracked under Section 17.2.
* **Unverified exact patch tag:** Exact latest crates.io patch version string as of Dec 2026 is unverified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** (`v4.0+`) pure-Rust API for dense embeddings, sparse embeddings, and cross-encoder reranking with zero Python/PyTorch daemon.
* Clean `rayon` parallel batching saturates CPU cores efficiently for background workspace indexing without requiring GPU VRAM.
* Eliminates running external embedding HTTP servers (`ollama`/Qt `GPT4All`/Python FastAPI) just to rank local retrieval results.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked inside `srx-index` through Sharbh's shared **`srx-onnx`**, ensuring `fastembed-rs`, `Silero VAD`, and local routing classifiers share a **single pinned `ort` version** and dynamic runtime library.
* **Hybrid retrieval pipeline:** Combines `SCIP` cross-file symbol graphs, Tree-sitter AST chunking, full-text lexical search, and `fastembed-rs` dense/sparse embeddings + cross-encoder reranking locally inside `srx-index` to feed tightly bounded context slices to agents.
* **Strict offline cache policy:** Disables implicit network fetches during indexing by pointing `fastembed-rs` at user-configured, checksum-verified offline model directories—explicitly marking semantic retrieval `Degraded` (falling back to lexical + `SCIP`) if no local embedding pack is installed.
* **CPU-first scheduling:** Runs background indexing batches under bounded `rayon` thread counts and idle Resource Lease Broker limits so active editor frames and terminals stay responsive.

### Structural Weaknesses Sharbh Refuses to Inherit
* Running Python/PyTorch embedding sidecars or Qt desktop apps (`GPT4All`) for local RAG.
* Linking multiple incompatible `ort` / `libonnxruntime` versions across separate worker crates.
* Silently hanging or downloading gigabytes of unverified ONNX weights on first launch in offline environments.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
