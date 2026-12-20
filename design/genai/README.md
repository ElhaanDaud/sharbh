# `genai`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [jeremychone/rust-genai](https://github.com/jeremychone/rust-genai)
* **Access & License:** Open-source, dual **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (Tokio, `reqwest`, `serde`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`genai`** (`jeremychone/rust-genai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jeremychone/rust-genai` | SPDX `Apache-2.0` | release `vid-0060-start` | stars `975` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`genai` is a lightweight, dual-licensed multi-provider Rust LLM HTTP client normalizing chat completions, streaming deltas, tool calling, and structured outputs across major cloud and local APIs:

* **Single normalized API:** Targets OpenAI, Anthropic, Gemini, Ollama, Groq, DeepSeek, and OpenAI-compatible endpoints behind one `Client` and unified message/event model.
* **Provider-adapter dispatch:** Maps model names and endpoint adapters transparently so switching from a frontier cloud model to a local `llama-server` or `Ollama` endpoint requires minimal caller code change.
* **Lean dependency surface:** Focuses on HTTP wire transport rather than forcing an opinionated agent loop, vector store, or workflow runtime.

---

## Architectural Trade-offs & Limitations

* **Lowest-common-denominator lag:** Provider-specific capabilities (fine-grained prompt caching breakpoints, reasoning/thinking token envelopes, native server-side compaction, AWS Bedrock event streams, or WebSocket realtime modes) often trail provider releases.
* **ADR candidate overlap:** Sharbh must pick **one** primary `LlmTransport` backend inside `srx-llm`—evaluating `genai` against **`opencode-ai`** (`packages/ai-rs/`) and Goose's **`oi-kit`**—so the workspace never carries three redundant LLM HTTP stacks.
* **No built-in egress proxy or cassette replay:** Callers must layer credential injection, secret redaction, `AdeSpanEvent` OTel mapping, and deterministic replay testing outside `genai`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual `MIT OR Apache-2.0` licensing, clean ergonomic Rust API, and narrow leaf-crate scope (HTTP client without framework lock-in).
* Covers OpenAI-compatible local servers directly, making `async-openai` redundant.

### How Sharbh Outperforms or Uses It
* **Candidate single `LlmTransport` backend owned exclusively by `srx-llm` (`Foundation`):**
  * Wrapped strictly behind Sharbh's internal `LlmTransport` trait so neither `srxd`, `srx-agent`, nor `srx-ui` depends on `genai` directly.
  * **Benchmarked via ADR against `opencode-ai` (`packages/ai-rs`) and `oi-kit`:** Selection weighs provider coverage (38–42 providers vs core set), `rustls`-only TLS hygiene (blocking `openssl-sys` via `cargo tree`), zero-copy SSE/Bedrock/WebSocket streaming, `#![deny(unsafe_code)]`, and cassette replay / PBT test coverage.
  * **Layered Sharbh security controls:** All outbound requests flow through Sharbh's host credential-injecting egress proxy (no raw API keys inside workers), emit sanitized `AdeSpanEvent` records, and enforce `Airgap-Local` mode offline.
  * **Eliminates redundant clients:** Selecting `genai` (or `opencode-ai`) immediately disqualifies adding `async-openai` or `baml-bridge`'s HTTP transport as a second stack.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links multiple overlapping LLM HTTP SDKs (`genai` + `opencode-ai` + `async-openai` + `baml-bridge` HTTP) into the same workspace.
* Never exposes raw API keys inside `srx-agent` or leaks provider SDK error types across crate boundaries.
* Never accepts OpenSSL linkage (`openssl-sys`) inside `reqwest` feature trees.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
