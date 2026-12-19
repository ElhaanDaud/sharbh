# `async-openai` (`64bit/async-openai`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Tokio, `reqwest`, `serde`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`async-openai`** (`64bit/async-openai`)

---

## Core Concepts & Technical Mechanisms

`async-openai` provides typed Rust bindings for OpenAI REST/streaming APIs (Chat Completions, Responses, Realtime, Embeddings) and OpenAI-compatible local servers.

---

## Architectural Trade-offs & Limitations

* **OpenAI-only wire schema:** Lacks native Anthropic, Gemini, Bedrock, and multi-provider adapters—making it redundant once Sharbh selects **`genai`** or **`opencode-ai`** (`packages/ai-rs/`) inside `ade-llm-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Complete, MIT-licensed Rust bindings for pure OpenAI-wire integrations.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Excluded to prevent duplicate LLM HTTP stacks inside `ade-llm-worker`. Both `genai` (`MIT OR Apache-2.0`) and `opencode-ai` (`MIT`, 38+ providers) already cover OpenAI and OpenAI-compatible local endpoints cleanly.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never carries both an OpenAI-only SDK and a multi-provider SDK inside the same workspace dependency graph.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
