# LLMLingua and LLMLingua-2 (`microsoft/LLMLingua`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [microsoft/LLMLingua](https://github.com/microsoft/LLMLingua)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python library (`PromptCompressor`) using small causal LMs (`LLMLingua`) or bidirectional Transformer encoders such as `XLM-RoBERTa-large` and `mBERT` (`LLMLingua-2`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LLMLingua and LLMLingua-2 (`microsoft/LLMLingua`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/LLMLingua` | SPDX `MIT` | release `v0.2.2` | stars `7,107` | pushed `2026-11-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LLMLingua (`v0.2.2`) compresses long natural-language prompts and RAG passages by scoring and dropping low-information tokens before sending requests to a frontier LLM.

* **Causal perplexity pruning (`LLMLingua`):** Computes token-level information entropy with a small causal model (GPT-2 or LLaMA-7B) to prune redundant prose tokens (up to 20x in ideal benchmarks).
* **Bidirectional token classification (`LLMLingua-2`):** Detailed in [arXiv:2403.12968](https://arxiv.org/abs/2403.12968), frames compression as binary token classification using bidirectional encoders (`XLM-RoBERTa-large`, `mBERT`) instead of unidirectional perplexity.
* **Data distillation pipeline:** Distills keep/drop labels from large LLMs onto compact encoders so compression aligns directly with faithfulness objectives rather than raw entropy.
* **3x–6x speedup:** Encoder-only classification in `LLMLingua-2` runs 3x–6x faster than autoregressive perplexity scoring while improving out-of-domain accuracy.
* **Structural force tokens:** Exposes `force_tokens=['\n', '.', '!', '?', ',']` and `chunk_end_tokens` inside `compress_prompt_llmlingua2` to protect sentence boundaries.
* **Task-agnostic mode:** Compresses meeting transcripts, RAG passages, and chat histories without requiring downstream task prompts during scoring.
* **Consecutive deduplication:** Supports `drop_consecutive=True` and `return_word_label=True` to remove repeated filler spans and inspect token retention decisions.
* **Pretrained checkpoint:** Publishes `microsoft/llmlingua-2-xlm-roberta-large-meetingbank` on Hugging Face for immediate local inference via PyTorch.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Python scripts and benchmark utilities; primary interface is the `PromptCompressor` Python API. |
| TUI | None | No interactive terminal interface. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | None | No official editor plugin; invoked inside RAG or orchestration middleware. |
| Web | Partial | External notebook and Hugging Face demo spaces; no bundled local web app. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Mode switch:** `use_llmlingua2=True` in `PromptCompressor(...)` switches from causal perplexity scoring to the `XLM-RoBERTa-large` token classifier.
* **Target ratio:** `rate=0.6` (or explicit `target_token`) controls how aggressively tokens are pruned during `compress_prompt_llmlingua2`.
* **Force-token guards:** `force_tokens` preserves punctuation and newlines; omitting code delimiters destroys syntax if passed source files.
* **Framework integrations:** Commonly wrapped inside `LangChain`, `LlamaIndex`, and external prompt-proxy pipelines.

---

## Architecture

```mermaid
flowchart LR
  Input["Long Prose / RAG Context"] --> Route["Content Classifier (srx-llm)"]
  Route --> Code["Code / Diffs / Traces (Bypass Neural Pass)"]
  Route --> Prose["Prose Only: Deterministic Reducers First"]
  Prose --> Opt["Optional Encoder Pass (LLMLingua-2 Pattern)"]
  Code --> CAS["Lossless CAS Backing (read_cas_span)"]
  Opt --> CAS
```

* Keeping raw bytes in `CAS` and restricting neural pruning strictly to prose blocks prevents syntax corruption and unrecoverable loss.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `7,107` GitHub stars, release `v0.2.2`, pushed `2026-11-30`, SPDX license `MIT` (`microsoft/LLMLingua`).
* **Paper claims:** [arXiv:2403.12968](https://arxiv.org/abs/2403.12968) reports `LLMLingua-2` runs 3x–6x faster than prior perplexity-based compressors while improving cross-domain faithfulness.
* **Benchmark note:** Sharbh contains no measured compression-accuracy or latency benchmark on developer chat histories or Rust codebase documentation.

---

## Architectural Trade-offs, Security & User Pain Points

* **Destructive on code and errors:** Dropping punctuation, symbols, identifiers, or indentation breaks source syntax, unified diffs, JSON schemas, and compiler stack traces.
* **Python and PyTorch weight:** Pulling PyTorch and Hugging Face transformers exceeds Sharbh's `<50 MB` idle pure-Rust daemon budget.
* **Irreversible deletion hazard:** Without external lossless storage, dropped tokens vanish permanently and trigger costly extra agent turns.
* **Small-payload latency loss:** Running an encoder model on short tool outputs costs more wall-clock latency than it saves on API prefill time.
* **Subtle semantic drift:** Aggressive `rate` settings drop negations, version numbers, or constraint qualifiers inside engineering specifications.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` research proving bidirectional token classification (`LLMLingua-2`) beats causal perplexity on speed and semantic faithfulness for long prose.
* Clean `force_tokens` and `return_word_label` API primitives for inspecting compressed spans.

### How Sharbh Outperforms or Uses It
* **Structure-first deterministic pipeline:** Runs pure-Rust shell, JSON, AST, and `FTS5` / `BM25` compressors before considering any neural pass.
* **Strict prose-only boundary:** Optional neural prose compression runs only inside `srx-llm` under explicit RAM/VRAM leases (`ort` / ONNX Runtime or local encoder), never touching code blocks, diffs, file paths, or error traces.
* **Lossless `CAS` recovery:** Stores exact uncompressed payloads in `CAS` so agents retrieve verbatim spans via `read_cas_span` whenever precision matters.
* **Zero Python runtime in core:** Excludes Python and PyTorch entirely from `srxd` and default worker paths.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python or PyTorch runtime dependency inside local ADE worker paths.
* No blind neural token deletion applied to source code, commands, JSON, or compiler diagnostics.
* No irreversible prompt compression without raw-span `CAS` recovery.

---

## Primary Sources

* [microsoft/LLMLingua GitHub repository](https://github.com/microsoft/LLMLingua)
* [LLMLingua-2 paper (arXiv:2403.12968)](https://arxiv.org/abs/2403.12968)
* [LLMLingua-2 XLM-RoBERTa-large checkpoint on Hugging Face](https://huggingface.co/microsoft/llmlingua-2-xlm-roberta-large-meetingbank)

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Headroom Dossier](../headroom/README.md)
* [Local LLM and Cluster Burst Feature Spec](../../features/compute.md)
* [Design Directory Index](../README.md)
