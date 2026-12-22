# LLMLingua and LLMLingua-2 (`microsoft/LLMLingua`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [microsoft/LLMLingua](https://github.com/microsoft/LLMLingua)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python library (`PromptCompressor`) using small causal LMs (`LLMLingua`) or bidirectional Transformer encoders such as `XLM-RoBERTa-large` and `mBERT` (`LLMLingua-2`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LLMLingua and LLMLingua-2 (`microsoft/LLMLingua`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/LLMLingua` | SPDX `MIT` | release `v0.2.2` | stars `7,115` | pushed `2026-11-30` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v0.2.2`, pushed `2026-11-30`):** Upstream maintains `7,107` GitHub stars under the permissive `MIT` license.
* **First generation (`LLMLingua`):** Introduced causal perplexity pruning with GPT-2 or LLaMA-7B style models to drop low-entropy prose tokens.
* **Second generation (`LLMLingua-2`):** Detailed in [arXiv:2403.12968](https://arxiv.org/abs/2403.12968), shifted to bidirectional token classification (`XLM-RoBERTa-large`, `mBERT`) with distilled keep/drop labels.
* **Task-agnostic expansion:** Added `compress_prompt_llmlingua2`, `force_tokens`, `chunk_end_tokens`, `drop_consecutive`, and `return_word_label` for RAG passages and transcripts.
* **Pretrained checkpoint release:** Published `microsoft/llmlingua-2-xlm-roberta-large-meetingbank` on Hugging Face for local PyTorch inference.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `use_llmlingua2=True` | `PromptCompressor` | Switches scorer from causal perplexity to bidirectional token classifier. | Content classifier in `srx-llm` routes prose-only blocks behind lease checks. |
| `rate` / `target_token` | Compression | Sets target retention ratio or token cap during pruning. | Budget-aware `srx-context` pipeline applies deterministic reducers first. |
| `force_tokens` | Safety guard | Protects delimiters such as `'\n'`, `'.'`, `'!'`, `'?'`, and `','`. | Strict syntax bypass skips code blocks, diffs, JSON, paths, and traces. |
| `chunk_end_tokens` | Chunking | Controls span boundaries for long document segmentation. | Tree-sitter AST and Markdown-section boundaries preserve structural units. |
| `drop_consecutive` | Deduplication | Collapses repeated filler spans inside prose passages. | Pure-Rust deterministic dedup runs with zero neural inference overhead. |
| `return_word_label` | Inspection | Emits per-token keep/drop labels for debugging compression output. | Lossless `CAS` backing lets agents inspect raw spans via `read_cas_span`. |

---

## Developer Workflow Analysis

1. **Select compressor mode:** The engineer instantiates `PromptCompressor` in Python with `use_llmlingua2=True` and downloads the Hugging Face encoder checkpoint.
2. **Tune retention guards:** The caller passes `rate=0.6`, `force_tokens`, and `chunk_end_tokens` to protect punctuation while trimming RAG text or transcripts.
3. **Send shortened prompt:** The proxy forwards compressed text to a frontier LLM API to cut prefill tokens and request cost.
4. **Replace risky pruning in Sharbh:** Sharbh runs pure-Rust deterministic reducers first, keeps code and errors untouched, backs every raw byte in `CAS`, and gates optional encoder passes under explicit RAM/VRAM leases.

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

## SWOT Analysis

* **Strengths:** Permissive `MIT` license, strong academic grounding ([arXiv:2403.12968](https://arxiv.org/abs/2403.12968)), faster bidirectional scoring (`3x–6x` paper claim), and `7,107` GitHub stars.
* **Weaknesses:** Heavy Python/PyTorch stack, destructive behavior on code and compiler traces, irreversible token drops, and poor latency value on short outputs.
* **Opportunities:** Supplies a validated prose-only compression pattern that Sharbh can adapt behind optional ONNX/`srx-llm` leases with lossless `CAS` recovery.
* **Threats:** Aggressive pruning deletes negations, version pins, or constraints, causing hallucinated patches and extra retry turns that erase savings.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unverified third-party checkpoint downloads risk model substitution. | Pin model weights by hash under `srx-llm` local store with explicit provenance checks. |
| Tampering | Token deletion silently alters security constraints, flags, or numeric bounds in specs. | Never compress code, diffs, JSON, or constraint lines; keep raw spans in `CAS`. |
| Repudiation | Proxies drop original prompt text without recording which tokens vanished. | Log compression metadata and raw `CAS` object IDs in `srx-audit.db`. |
| Information Disclosure | External RAG proxies may forward sensitive prose to remote compression endpoints. | Run optional compression strictly offline inside local `srx-llm` workers. |
| Denial of Service | PyTorch encoder CPU/VRAM spikes stall interactive coding sessions. | Gate encoder runs behind the `srx-kernel` Resource Lease Broker with priority preemption. |
| Elevation of Privilege | Untrusted Python dependencies in ML stacks widen arbitrary code execution risk. | Exclude Python and PyTorch completely from `srxd` and default pure-Rust paths. |

---

## Competitive Positioning and TCO

| Capability / Dimension | LLMLingua (`v0.2.2`) | Deterministic AST/Shell Slicing | Sharbh Pipeline (`srx-llm` + `CAS`) |
| --- | --- | --- | --- |
| License | `MIT` | Pure-Rust `MIT` | Core `MIT` |
| Runtime stack | Python + PyTorch + Transformers | Native Rust binary | Native Rust; optional ONNX lease |
| Idle RSS / footprint | Multi-hundred MB to GB (`Unmeasured` here) | Negligible in-process memory | Target `<50 MB` idle `srxd` RSS |
| Code & trace safety | Drops syntax tokens if misapplied | Preserves syntax and line numbers | Strict prose-only neural boundary |
| Air-gap / offline mode | Offline after checkpoint download | Fully offline | Fully offline with local `CAS` |
| Operating cost / TCO | GPU/CPU cost + retry risk on code | Zero model cost; predictable latency | Lower TCO via deterministic-first pass |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Context-budget engineer:** Needs lower API prefill cost on long meeting transcripts and RAG prose without rewriting downstream agent loops.
* **Agent systems team:** Needs lossless recovery of exact requirements, stack traces, and identifiers when compressed summaries omit details.
* **Edge/laptop operator:** Needs low idle RAM and offline execution without installing PyTorch, CUDA wheels, or Python virtual environments.
* **Switching friction and migration:** Replacing Python middleware with `srx-context` removes virtual-env churn and eliminates silent code-corruption debugging.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Syntax corruption | Neural pass runs on source code, diffs, or JSON | Broken patches and wasted agent turns | Critical | Bypass neural compression whenever content classifier detects code, diffs, or errors. |
| Silent constraint loss | Aggressive `rate` drops negations or version numbers | Agent violates spec or introduces regression | High | Keep verbatim source in `CAS` and provide `read_cas_span` verification tool. |
| Negative latency trade-off | Encoder runs on short tool output payloads | Wall-clock time increases without cost gain | Medium | Skip neural pass below configurable token threshold; use deterministic reducers first. |
| Memory exhaustion | Co-loaded encoder competes with local coding model | Host swaps or OOMs on unified-RAM laptops | High | Acquire explicit RAM/VRAM lease from `srx-kernel` before loading encoder weights. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | RAG pipeline builders, context-budget engineers, and LLM middleware teams seeking lower frontier API prefill bills on long transcripts and documents. |
| **Positioning & Messaging** | Microsoft positions `LLMLingua` (`v0.2.2`) and `LLMLingua-2` ([arXiv:2403.12968](https://arxiv.org/abs/2403.12968)) as task-agnostic prompt compression that accelerates pruning by `3x–6x` via distilled encoders. |
| **Distribution & Acquisition Channels** | Acquires developers through GitHub (`microsoft/LLMLingua`, `7,115` stars), `arXiv` research citations, Hugging Face (`llmlingua-2-xlm-roberta-large-meetingbank`), `LangChain`, and `LlamaIndex`. |
| **Pricing, Packaging & Monetization** | Releases Python `PromptCompressor` code and checkpoints at `$0` under `MIT`; hosted API or enterprise support monetization remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Engineer installs `PromptCompressor` via Python, sets `use_llmlingua2=True` and `rate=0.6`, wraps RAG inputs, and observes reduced prompt token counts. |
| **Ecosystem, Partnerships & Moats** | Academic credibility, `LangChain` and `LlamaIndex` middleware adapters, and pretrained `XLM-RoBERTa-large` and `mBERT` weights anchor ecosystem reach. |
| **Retention, Expansion & Risks** | Developer usage erodes on coding workflows when dropped punctuation breaks diffs or JSON, PyTorch bloats laptop RAM, and short-output latency outweighs savings (`Undisclosed` retention). |

### Sharbh Counter-GTM Playbook

* Target teams whose Python `PromptCompressor` proxies drop negations, version numbers, or code syntax, or breach `<50 MB` idle RSS daemon budgets.
* Migrate pipelines to pure-Rust `srx-context` (`ADR-0003`, `ADR-0011`), running deterministic shell, JSON, AST, and `FTS5`/`BM25` reducers first. Back raw bytes in `CAS` (`read_cas_span`), and gate ONNX prose passes under `srx-kernel` leases.
* Counter with lossless syntax safety: Sharbh never deletes tokens inside source code, diffs, JSON, or compiler traces, and carries zero Python or PyTorch runtime dependencies.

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
* [Inference ADR](../../adr/0011-inference.md)
* [Search ADR](../../adr/0003-search.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
