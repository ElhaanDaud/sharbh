# outlines

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [dottxt-ai/outlines](https://github.com/dottxt-ai/outlines) (core engine: [dottxt-ai/outlines-core](https://github.com/dottxt-ai/outlines-core))
* **Access & License:** **`Apache-2.0`** (`dottxt-ai/outlines` and `dottxt-ai/outlines-core`)
* **Language / Stack:** **Python** (`outlines`) + **Rust** core (`outlines-core` with `pyo3` bindings)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`outlines` (`outlines-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dottxt-ai/outlines` | SPDX `Apache-2.0` | release `1.3.3` | stars `16,062` | pushed `2026-12-01` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Outlines (`dottxt-ai/outlines`) and its Rust engine (`outlines-core`, built with Hugging Face) implement **FSM-based structured generation** by compiling JSON Schemas, regexes, and grammars upfront into finite-state automata intersected with the model vocabulary.

* **Upfront FSM index compilation:** Precomputes transition tables mapping every grammar state to allowed tokenizer IDs before token generation starts.
* **JSON Schema to regex lowering:** Translates `Pydantic` models and JSON Schemas into regular expressions consumed by the Rust FSM builder.
* **Context-free grammar (`Lark`) support:** Accepts custom CFG rules alongside regex and JSON constraints for DSL output generation.
* **Rust core (`outlines-core`):** Ports heavy FSM-vocabulary intersection algorithms from Python into Rust for faster compilation and cross-language bindings.
* **`pyo3` Python bindings:** Exposes `outlines-core` indices to the Python `outlines` library powering local `transformers`, `vLLM`, and `llama.cpp` integrations.
* **Zero-failure logit masking:** Masks disallowed token logits to `-inf` on every decoding step, preventing malformed JSON or schema violations.
* **Caching for repeated schemas:** Amortizes heavy upfront index construction cleanly only when identical schemas repeat across thousands of batch calls.
* **Multiple backend wrappers:** Ships Python adapters targeting `transformers`, `llama-cpp-python`, `MLX`, `vLLM`, `SGLang`, and OpenAI-compatible clients.
* **Portable state-machine index:** Serializes precompiled FSM indices for reuse across inference workers serving static extraction schemas.
* **Superseded for dynamic tool schemas:** Contrasts sharply with lazy Earley/derivative engines (`llguidance`) built specifically for per-turn dynamic MCP tool sets.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Python/Rust library stack only; no standalone developer CLI. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension or LSP integration. |
| Web | Not shipped | Server-side/inference library component only. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Rust crate:** `outlines-core` on crates.io ships the FSM compiler standalone, though primary ergonomics target Python via `pyo3`.
* **Caching controls:** Outlines caches compiled FSM indices on disk (`OUTLINES_CACHE_DIR`) to mask repeated upfront compile latency.
* **Backend ecosystems:** Historically bundled inside `vLLM` and `SGLang` alongside newer `xgrammar` and `llguidance` backends.

---

## Architecture

```mermaid
flowchart LR
    Schema["JSON Schema / Pydantic / Regex / Lark"] --> Regex["Schema-to-Regex Compiler"]
    Vocab["Model Tokenizer Vocabulary"] --> Core["outlines-core (Rust FSM Intersection)"]
    Regex --> Core
    Core --> Cache["Static FSM Transition Table Cache"]
    Cache --> Mask["Per-Step Logit Mask (-inf)"]
    Mask --> Engine["Python Backend (transformers / vLLM / llama.cpp)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `1.3.3` carries `16,062` GitHub stars with commits pushed `2026-12-01`.
* **Competitive latency gap:** Competing lazy engine **`llguidance`** (`MIT`) computes per-step masks in `~50 µs` CPU time without upfront full-vocabulary FSM compilation; upfront Outlines compilation spikes `TTFT` and memory on unique per-request schemas (`unmeasured` exact Sharbh dynamic-MCP TTFT table).
* **Caching assumption:** Performs best on static schemas reused across batches rather than turn-by-turn mutating agent tool lists.

---

## Architectural Trade-offs, Security & User Pain Points

* **High TTFT on dynamic agent schemas:** Coding agents alter available MCP tools and `Cedar`-granted capabilities every turn—triggering repeated full-vocabulary FSM compilation pauses.
* **Memory spike per unique grammar:** Storing full state-by-vocabulary transition indices inflates RAM when serving dozens of distinct schemas concurrently.
* **Python/`pyo3` orientation:** Ergonomics, docs, and examples center on Python rather than idiomatic zero-Python pure-Rust inference workers.
* **Duplicate masking crate risk:** Keeping both `outlines-core` and `llguidance` inside `srx-llm` duplicates tokenizer/grammar plumbing and bloats builds.
* **Strictly superseded by `llguidance`:** `llguidance` (`MIT`) delivers faster cold startup via Earley CFG parsing + lazy derivative regex lexing (`derivre`) with native `llama.cpp`, `vLLM`, and `SGLang` support.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pioneered `Apache-2.0` FSM-vocabulary intersection for reliable structured LLM outputs and remains useful as a reference for static batch extraction schemas.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Excluded from Sharbh's `MIT` Cargo graph and release archives; replaced directly by lazy-compiling pure-Rust **`llguidance`** (`MIT`) inside `srx-llm`.
* **Dynamic MCP schema speed:** `llguidance` compiles per-turn `Cedar`-filtered MCP tool schemas lazily with `~50 µs` CPU per-step masking and minimal cold startup delay.
* **Zero Python/`pyo3` clutter:** Standardizing on one pure-Rust grammar engine removes redundant crates and Python binding overhead.

### Structural Weaknesses Sharbh Refuses to Inherit

* Blocking first-token generation on upfront full-vocabulary FSM compilation whenever MCP tool schemas change.
* Carrying Python/`pyo3`-oriented dependencies inside a pure-Rust inference worker.

---

## Primary Sources

* [dottxt-ai/outlines GitHub repository](https://github.com/dottxt-ai/outlines)
* [dottxt-ai/outlines-core Rust crate repository](https://github.com/dottxt-ai/outlines-core)
* [outlines-core API docs on docs.rs](https://docs.rs/outlines-core)
* [Hugging Face collaboration blog on outlines-core](https://huggingface.co/blog)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [llguidance Dossier](../llguidance/README.md)
* [XGrammar Dossier](../xgrammar/README.md)
* [Design Directory Index](../README.md)
