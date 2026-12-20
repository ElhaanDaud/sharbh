# Rig (`0xPlaygrounds/rig`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Tokio async)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rig** (`0xPlaygrounds/rig`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `0xPlaygrounds/rig` | SPDX `MIT` | release `v0.47.2` | stars `9,496` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Rig provides modular Rust traits uniting LLM providers, embedding models, vector stores, tool calling, and multi-agent pipeline ergonomics inside one crate ecosystem.

---

## Architectural Trade-offs & Limitations

* **Opinionated loop & dependency coupling:** Binding Sharbh's kernel to Rig's agent loop and provider abstractions duplicates `LlmTransport` (`genai` / `opencode-ai`) and lags rapidly evolving provider features (prompt caching, reasoning envelopes, server-side compaction).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Idiomatic MIT-licensed Rust trait patterns for composing tools, embeddings, and provider adapters.

### How Sharbh Outperforms or Uses It
* **Clean-room trait reference (`Supersede`):** Sharbh keeps one thin internal `LlmTransport` trait inside `srx-llm` (`genai` or `opencode-ai`) and one deterministic loop in `srx-agent` backed by `Cedar`, `TrustRank`, and SQLite circuit breakers—zero duplicate SDK wrapper layer.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never stacks Rig's agent/vector framework on top of `rmcp`, `genai`/`opencode-ai`, and `srx-kernel` simultaneously.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
