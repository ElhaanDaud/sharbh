# `llguidance` (`guidance-ai/llguidance`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [guidance-ai/llguidance](https://github.com/guidance-ai/llguidance) | [crates.io/crates/llguidance](https://crates.io/crates/llguidance)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** constrained-decoding engine (JSON Schema, regex, Lark-like CFG) + C/Python/TS bindings (`toktrie`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guidance-ai/llguidance` | SPDX `MIT` | release `v1.11.0` | stars `936` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Benchmark and grammar test binaries; primary artifact is an embeddable Rust crate. |
| **TUI** | None | Library only. |
| **Desktop GUI** | Library | Embedded inside local LLM inference runtimes (`srx-llm`, `mistral.rs`, `llama.cpp`). |
| **IDE** | Library | Guarantees syntactically valid tool-call JSON payloads for agent loops. |
| **Web** | Library | Integrated into Chromium browser AI (`window.ai`) and WASM-compatible Rust builds. |
| **Mobile** | Library | Pure-Rust `toktrie` + parser core embeds cleanly on mobile targets. |
| **Tablet** | Library | Same mobile crate path. |
| **TV** | None | Inference-layer library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime integrations:** Ships native backends for `vLLM` (`--grammar-backend llguidance`), `SGLang`, `llama.cpp` (`-DLLAMA_LLGUIDANCE=ON`), `mistral.rs`, `onnxruntime-genai`, `TensorRT-LLM` (`LLGTRT`), and Chromium.
* **Grammar formats:** Accepts official JSON Schema subsets, regular expressions, and Lark-like Context-Free Grammars (`CFG`) that embed localized JSON schemas or regexes.
* **Companion benchmarks:** `JSONSchemaBench` (`10,000+` real-world schemas) and `MaskBench` micro-benchmark mask computation across tokenizers.

---

## Core Concepts and Technical Mechanisms

* **Per-token logit masking (`toktrie`):** Computes a boolean bitmask over the full vocabulary at each decoding step, zeroing probabilities of every token violating the grammar before sampling — guaranteeing syntactic conformance with zero retry loops.
* **Microsecond CPU mask computation:** Written in pure Rust (`~50 µs` per token for a `128k`-token vocabulary) with minimal compilation startup latency compared to Python FSA generators.
* **Async GPU/CPU overlap:** Computes the next token mask on CPU concurrently while the GPU executes the preceding transformer forward pass, yielding near-zero wall-clock decoding overhead.
* **Fast-forward deterministic spans:** Injects mandatory literal tokens (JSON braces, fixed keys, colons) directly without invoking full GPU sampling steps when only one token transition is valid.
* **Broad schema coverage:** Handles nested objects, arrays, enums, conditionals, regex patterns, and hybrid CFG grammars across `10,000+` `JSONSchemaBench` schemas.

```mermaid
flowchart LR
    Schema["Tool JSON Schema / CFG / Regex"] --> Comp["llguidance Parser Compiler (Rust)"]
    Comp --> Trie["toktrie Mask Engine (~50 us / token)"]
    Gpu["GPU Forward Pass (LLM Logits)"] --> Sample["Masked Token Sampler"]
    Trie --> Sample
    Sample --> Out["Guaranteed Valid Tool Call JSON"]
```

---

## Empirical Metrics and Benchmarks

* **Mask latency:** Upstream reports **`~50 µs` CPU time per token** for a `128k` tokenizer vocabulary.
* **Benchmark coverage:** Evaluated against **`JSONSchemaBench`** (`10,000+` real-world JSON schemas) and **`MaskBench`**.
* **Adoption:** `936` GitHub stars (`guidance-ai/llguidance`, `v1.11.0`, pushed `2026-12-18`); embedded in `vLLM`, `SGLang`, `llama.cpp`, `mistral.rs`, and Chromium.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-memory grammar engine with zero filesystem, network, or shell access. *Critical distinction:* Grammar compliance guarantees **syntactic shape only** — it does *not* guarantee semantic safety, safe file paths, or benign shell arguments.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `guidance-ai/llguidance` as of `2026-12-20`. Enforce grammar compilation timeouts and schema-size limits against pathological regex/CFG backtracking bombs from untrusted MCP tool schemas.
* **Semantic illusion (pain point):** Developers sometimes mistake valid JSON schema output for validated security invariants, skipping `Cedar` and semantic validators.
* **Tokenizer alignment (pain point):** Requires exact vocabulary byte-level alignment with the target model (`toktrie` adapter per tokenizer family).

---

## Architectural Trade-offs and Limitations

* **Syntax vs. semantics:** Still requires post-generation typed Rust deserialization (`serde` + semantic checks) and `AgentPolicyGate` (`Cedar`) enforcement.
* **Tokenizer coupling:** Wrong tokenizer tables cause silent grammar misalignment or illegal token stalls.
* **No remote API control:** Applies directly to local inference engines (`srx-llm`); hosted APIs enforce structured outputs server-side.
* **Complex schema edge cases:** Extreme recursive schemas or unbounded regexes require explicit compilation caps.

---

## How Sharbh Surpasses or Uses This

### What Makes `llguidance` Effective Today

* `~50 µs`/token pure-Rust `MIT` mask engine running asynchronously alongside GPU passes with zero Python dependency.
* First-class integration across `mistral.rs`, `llama.cpp`, `vLLM`, and `SGLang`, validated on `10,000+` real schemas (`JSONSchemaBench`).

### How Sharbh Outperforms or Uses It

* **`Foundation` structured-output layer (`srx-llm`):** Embeds `llguidance` behind Sharbh's `GrammarConstraint` trait (`ADR-0002`, `ADR-0004`, `FF-025`) to constrain local tool calls, edit payloads, and Task DAG IR updates cleanly inside `srx-llm` worker processes.
* **Enforces schema caps + semantic `Cedar` gates:** Caps compilation size/time for MCP-supplied JSON schemas and validates every decoded payload through `AgentPolicyGate` (`Cedar`) before execution. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Legacy Python constrained-decoding libraries (`Outlines`) adding interpreter overhead and slow first-token latency.
* Treating syntactic JSON validity as sufficient security authorization.
* Compiling unbounded untrusted MCP schemas without resource caps.

---

## Primary Sources

* [llguidance GitHub Repository](https://github.com/guidance-ai/llguidance)
* [llguidance Releases (`v1.11.0`)](https://github.com/guidance-ai/llguidance/releases)
* [Generating Structured Outputs from Language Models (`JSONSchemaBench`)](https://arxiv.org/abs/2501.10868)
* [vLLM Structured Outputs Docs](https://docs.vllm.ai)

---

## Cross-References

* [mistral.rs Dossier](../mistral-rs/README.md)
* [Outlines Dossier](../outlines/README.md)
* [XGrammar Dossier](../xgrammar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
