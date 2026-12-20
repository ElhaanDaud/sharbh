# `genai`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [jeremychone/rust-genai](https://github.com/jeremychone/rust-genai)
* **Access & License:** Open-source, dual **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** (`tokio`, `reqwest`, `serde`) native-protocol multi-provider LLM client
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`genai`** (`jeremychone/rust-genai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jeremychone/rust-genai` | SPDX `Apache-2.0` | release `vid-0060-start` | stars `975` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`genai` (`jeremychone/rust-genai`) is a lightweight, dual-licensed multi-provider Rust LLM HTTP client normalizing chat completions, streaming SSE deltas, reasoning thoughts, and tool calls across cloud and local APIs behind one `Client`.

* **Unified `Client` entrypoint:** Exposes `Client::new()`, `ClientBuilder`, and `ClientConfig` managing connection pooling (`reqwest`) and resolver hooks.
* **Native-protocol `Adapter` layer:** Uses static dispatch (`genai::adapter::Adapter` and `AdapterDispatcher`) to translate generic requests into native vendor JSON schemas rather than assuming OpenAI-only payloads.
* **Model-prefix auto-routing:** Dispatches requests (`exec_chat`, `exec_chat_stream`) automatically by model prefix across `OpenAI`, `Anthropic`, `Gemini`, `Ollama`, `DeepSeek`, `Groq`, `xAI`, `OpenRouter`, `Mistral`, `Kimi`, and `FireworksAI`.
* **Pluggable `AuthResolver`:** Intercepts API-key lookup dynamically at request time via `genai::resolver::AuthResolver`, ideal for rotated credentials or proxy tokens.
* **Custom `ServiceTargetResolver`:** Overrides endpoints, auth, and target models dynamically per call for private gateways, regional proxies, or local `llama-server` instances.
* **Unified `ChatRequest` & streaming:** Normalizes multi-turn messages, tool calls, thought signatures, and SSE deltas into `ChatStream` / `StreamChunk` async iterators.
* **OpenAI-compatible fallback:** Covers local `Ollama`, `vLLM`, `OMLX`, and custom OpenAI-wire endpoints cleanly without requiring `async-openai`.
* **Zero opinionated agent loop:** Scopes strictly to HTTP wire transport—no forced vector store, workflow graph, or prompt framework.
* **Zero-panic production posture:** Emphasizes typed error returns across parsing and transport paths instead of panicking on unexpected upstream fields.
* **Permissive leaf-crate fit:** Dual `MIT OR Apache-2.0` licensing aligns cleanly with Sharbh's `MIT` core and Cargo license allowlist.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Pure Rust library crate; callers build binaries. |
| TUI | Not shipped | No terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Not shipped | Async server/desktop HTTP client library only. |
| Mobile | Indirect | Usable inside Rust mobile cores when compiled with `rustls`. |
| Tablet | Indirect | Same Rust library embedding path. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Provider env vars:** Reads standard keys (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY`, `DEEPSEEK_API_KEY`, `XAI_API_KEY`, `MISTRAL_API_KEY`, `OPENROUTER_API_KEY`) unless overridden by `AuthResolver`.
* **Local target overrides:** `ServiceTargetResolver` routes requests to arbitrary loopback URLs (`Ollama`, `llama-server`, `OMLX`) without touching global env vars.
* **TLS note:** Audit `reqwest` feature trees via `cargo tree` to force `rustls` and block `openssl-sys`.

---

## Architecture

```mermaid
flowchart LR
    Agent["srx-agent / Sharbh Caller"] --> Trait["Sharbh LlmTransport Trait (srx-llm)"]
    Trait --> Client["genai::Client (ClientBuilder / ClientConfig)"]
    Client --> Auth["AuthResolver & ServiceTargetResolver"]
    Client --> Dispatch["AdapterDispatcher (Static Dispatch)"]
    Dispatch --> Adapters["OpenAI / Anthropic / Gemini / Ollama / DeepSeek / Groq"]
    Adapters --> Proxy["Host Egress Proxy (rustls + Redaction)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Holds `975` GitHub stars with active commits pushed `2026-12-19`.
* **Provider breadth:** Covers `11+` named native/compatible provider families (versus OpenAI-only `async-openai` and 38–42 providers inside `opencode-ai` `packages/ai-rs`).
* **Measured runtime benchmarks:** Upstream publishes no reproducible SSE allocation or p99 framing benchmarks (`unmeasured` vs. `opencode-ai` `packages/ai-rs` and `oi-kit` ADR shootout).

---

## Architectural Trade-offs, Security & User Pain Points

* **Lowest-common-denominator feature lag:** Vendor-specific features (fine-grained prompt-cache breakpoints, Bedrock event streams, server-side compaction, WebSocket Realtime) frequently trail upstream launches.
* **ADR overlap with `opencode-ai` and `oi-kit`:** Sharbh must pick **one** `LlmTransport` backend inside `srx-llm` to prevent carrying duplicate HTTP client stacks.
* **No built-in egress proxy or cassette replay:** Callers must wrap `genai` with credential sealing, secret redaction, `AdeSpanEvent` OTel mapping, and deterministic replay fixtures.
* **No `models.dev` metadata built in:** Context window limits, pricing tables, and capability flags must come from a separate catalog (`models.dev`).
* **TLS transitive check required:** Must verify `reqwest` never pulls `openssl-sys` inside Cargo feature unification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Dual `MIT OR Apache-2.0` Rust crate with clean static-dispatch `Adapter` design, dynamic `AuthResolver` / `ServiceTargetResolver` hooks, and narrow leaf-crate scope.
* Covers OpenAI-compatible local servers natively, rendering `async-openai` redundant.

### How Sharbh Outperforms or Uses It

* **Candidate `Foundation` inside `srx-llm` only:** Wrapped strictly behind Sharbh's `LlmTransport` trait so `srxd`, `srx-agent`, and `srx-ui` never depend on `genai` types directly.
* **ADR-gated single stack:** Benchmarked against `opencode-ai` (`packages/ai-rs`) and Goose's `oi-kit` on provider count, `rustls`-only hygiene, SSE/Bedrock/WS support, `#![deny(unsafe_code)]`, and cassette replay coverage.
* **Layered Sharbh security:** All outbound traffic transits Sharbh's host credential-injecting egress proxy with `Airgap-Local` enforcement and sanitized `AdeSpanEvent` telemetry.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking multiple overlapping LLM HTTP SDKs (`genai` + `opencode-ai` + `async-openai`) inside one workspace.
* Passing raw API keys into `srx-agent` workers or leaking vendor SDK errors across crate boundaries.
* Accepting `openssl-sys` linkage via transitive `reqwest` defaults.

---

## Primary Sources

* [jeremychone/rust-genai GitHub repository](https://github.com/jeremychone/rust-genai)
* [genai crate on crates.io](https://crates.io/crates/genai)
* [genai API documentation on docs.rs](https://docs.rs/genai)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1)
* [async-openai Dossier](../async-openai/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
