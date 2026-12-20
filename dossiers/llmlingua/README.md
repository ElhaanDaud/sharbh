# LLMLingua and LLMLingua-2 (`microsoft/LLMLingua`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/microsoft/LLMLingua`
* **Access and License:** Open-source **`MIT`**
* **Language / Stack:** Python library using small causal models (`LLMLingua`) or bidirectional Transformer encoders such as `XLM-RoBERTa-large` (`LLMLingua-2`)
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/LLMLingua` | SPDX `MIT` | release `v0.2.2` | stars `7,107` | pushed `2026-11-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

LLMLingua compresses long natural-language prompts and RAG documents by scoring and dropping low-information tokens before the main LLM call.

* **`LLMLingua`:** Uses perplexity from a small causal model (for example GPT-2 or LLaMA) to prune redundant tokens up to `20×` in ideal prose benchmarks.
* **`LLMLingua-2`:** Frames compression as token classification using distilled data on a bidirectional encoder (`XLM-RoBERTa-large`). It runs `3–6×` faster than `LLMLingua` with better out-of-domain accuracy.
* **Task-agnostic filtering:** Keeps key entities and logic words across RAG passages, chat logs, and meeting transcripts.

---

## Architectural Trade-offs and Limitations

* **Destructive on code and errors:** Dropping punctuation, symbols, identifiers, or whitespace breaks source syntax, diffs, JSON schemas, and stack traces.
* **Python and PyTorch runtime:** Adds heavy memory, startup latency, and supply-chain footprint unsuitable for a `<50 MB` local daemon.
* **Irreversible pruning:** Unlike `CCR` or `CAS`, token deletion drops original text unless an external store keeps raw bytes.
* **Latency vs benefit:** Running an encoder model on small payloads can cost more wall-clock time than it saves on fast API calls.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Shows measurable compression ratios on long natural-language RAG contexts and historical transcripts.
* Replaces slow autoregressive perplexity passes with faster bidirectional token classification (`LLMLingua-2`).

### How Sharbh Outperforms or Uses It

* **Structure-first pipeline:** Sharbh runs deterministic Rust compressors (shell, JSON, AST, FTS5, and `CAS`) before any neural pass.
* **Strict prose-only boundary:** Any optional neural prose compressor runs strictly inside `srx-llm` under explicit VRAM leases. It never touches code blocks, diffs, paths, or error traces.
* **Lossless fallback:** Raw uncompressed inputs stay in `CAS` so agents fetch exact bytes via `read_cas_span`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python and PyTorch dependencies inside local ADE worker paths.
* Neural token deletion applied blindly to source code, commands, or compiler diagnostics.
* Irreversible compression with no raw-span recovery store.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Headroom Dossier](../headroom/README.md)
* [Local LLM and Cluster Burst Feature Spec](../../features/compute.md)
* [Design Directory Index](../README.md)
