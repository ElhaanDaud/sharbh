# `async-openai` (`64bit/async-openai`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [64bit/async-openai](https://github.com/64bit/async-openai)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Tokio, `reqwest`, `serde`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`async-openai`** (`64bit/async-openai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `64bit/async-openai` | SPDX `MIT` | release `async-openai-v0.43.0` | stars `2,050` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`async-openai` provides typed Rust bindings for OpenAI REST/streaming APIs (Chat Completions, Responses, Realtime, Embeddings) and OpenAI-compatible local servers.

---

## Architectural Trade-offs & Limitations

* **OpenAI-only wire schema:** Lacks native Anthropic, Gemini, Bedrock, and multi-provider adapters—making it redundant once Sharbh selects **`genai`** or **`opencode-ai`** (`packages/ai-rs/`) inside `srx-llm`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Complete, MIT-licensed Rust bindings for pure OpenAI-wire integrations.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Excluded to prevent duplicate LLM HTTP stacks inside `srx-llm`. Both `genai` (`MIT OR Apache-2.0`) and `opencode-ai` (`MIT`, 38+ providers) already cover OpenAI and OpenAI-compatible local endpoints cleanly.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never carries both an OpenAI-only SDK and a multi-provider SDK inside the same workspace dependency graph.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
