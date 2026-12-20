# `async-openai` (`64bit/async-openai`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [64bit/async-openai](https://github.com/64bit/async-openai)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Tokio, `reqwest`, `serde`, `tower`, optional WASM target)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`async-openai`** (`64bit/async-openai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `64bit/async-openai` | SPDX `MIT` | release `async-openai-v0.43.0` | stars `2,050` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`async-openai` provides unofficial typed Rust bindings for the OpenAI REST, SSE, and WebSocket APIs plus OpenAI-compatible local servers.

* **Granular Cargo feature flags:** Splits compilation across `responses`, `realtime`, `realtime-types`, `chat-completion`, `audio`, `image`, `embedding`, `fine-tuning`, `batch`, `file`, `vectorstore`, `assistant`, and `administration` features.
* **Builder-pattern requests:** Uses typed `*Args` structs such as `CreateResponseArgs` to construct validated request payloads before serialization.
* **Unified Responses API client:** Exposes `client.responses()` for OpenAI's stateful multi-turn agentic endpoint beyond legacy Chat Completions.
* **Multimodal Realtime bindings:** Supports WebSocket client-server events and ephemeral client secrets through the `realtime` feature flag.
* **Bring Your Own Types (`byot`):** Allows callers to substitute custom `serde` structs for request and response payloads when upstream schemas drift.
* **Automatic backoff retries:** Retries non-streaming requests and multipart forms with exponential backoff on HTTP 429 rate limits.
* **Server-Sent Events streaming:** Streams incremental token deltas over Tokio async streams for Chat Completions and Responses calls.
* **Tower middleware hooks:** Integrates with `tower` layers for custom tracing, headers, or circuit breakers on outbound HTTP requests.
* **WebAssembly target support:** Compiles selected client modules to WASM for browser or edge hosts that omit native TLS stacks.
* **Configuration layer:** Reads `OpenAIConfig` defaults from environment variables and supports custom `api_base` overrides for local proxies.
* **Single-vendor type hierarchy:** Encodes OpenAI-specific error objects, tool-call shapes, and reasoning-token fields directly in the public API.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Library crate only; callers build separate binaries. |
| TUI | Not shipped | No terminal user interface. |
| Desktop GUI | Not shipped | No desktop shell. |
| IDE | Not shipped | No editor extension or LSP server. |
| Web | Library-only (WASM) | Optional WASM compilation for client-side HTTP calls; no hosted UI. |
| Mobile | Not shipped | No iOS or Android app. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment variables:** `OPENAI_API_KEY`, `OPENAI_ADMIN_KEY`, `OPENAI_BASE_URL`, and `OPENAI_ORG_ID` configure the default `OpenAIConfig` builder.
* **Cargo feature flags:** `byot` bypasses strict response structs; `native-tls` vs `rustls` switches the underlying `reqwest` TLS backend.
* **Community wrappers:** Third-party crates wrap `async-openai` for Azure OpenAI, vLLM, and LiteLLM endpoints via `OPENAI_BASE_URL` overrides.

---

## Architecture

```mermaid
flowchart LR
    App["Rust Caller"] --> Args["Typed *Args Builders"]
    Args --> Client["async-openai Client"]
    Client --> Config["OpenAIConfig (env vars)"]
    Client --> Tower["tower Middleware & Retry"]
    Tower --> Reqwest["reqwest HTTP/SSE & WS"]
    Reqwest --> OpenAI["OpenAI API / Compatible Base URL"]
```

---

## Empirical Metrics & Benchmarks

* **Measured upstream benchmarks:** Upstream publishes no official latency, memory, or throughput benchmarks (`unmeasured` runtime overhead).
* **Dependency & scope baseline:** `v0.43.0` carries `2,050` GitHub stars and isolates endpoints behind 13+ Cargo feature flags to trim compile time and binary size.
* **Redundancy cost:** Adding `async-openai` beside a multi-provider crate duplicates `reqwest`, TLS configuration, SSE parsing, and retry logic inside one workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **OpenAI-only wire schema:** Lacks native Anthropic Messages, Google Gemini, AWS Bedrock, and local GGUF provider adapters.
* **Fast schema churn:** Rapid OpenAI API revisions break strict `serde` deserialization until maintainers release a new crate minor version or callers enable `byot`.
* **Duplicate TLS and HTTP stacks:** Mixing `async-openai` with another LLM client creates conflicting `reqwest` and `rustls` dependency versions in `Cargo.lock`.
* **Proxy incompatibility:** OpenAI-compatible servers (vLLM, Ollama, llama.cpp) frequently diverge on optional fields, triggering deserialization failures on non-`byot` builds.
* **Security & CVE status:** No high-profile CVEs are publicly tracked against `64bit/async-openai`; risk focuses on dependency bloat and unvalidated `OPENAI_BASE_URL` redirects if untrusted repos set environment variables.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Complete, `MIT`-licensed typed Rust bindings covering Responses, Realtime, audio, batches, and vector stores.
* Granular feature flags and `byot` escape hatches reduce compile friction for pure OpenAI-wire tools.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `async-openai` from its `MIT` core workspace to avoid duplicate LLM HTTP stacks inside `srx-llm`.
* **Multi-provider native client:** `srx-llm` builds on one multi-provider boundary (evaluating `genai` and `opencode-ai` designs) that covers OpenAI, Anthropic, Gemini, Bedrock, and local endpoints uniformly.
* **Unified `rustls` + HTTP/3 transport:** One shared HTTP client enforces strict TLS roots, credential sealing, and prompt-cache affinity across every provider.

### Structural Weaknesses Sharbh Refuses to Inherit

* Carrying both a single-vendor OpenAI SDK and a multi-provider SDK inside the same workspace dependency graph.
* Hard-coding OpenAI-only tool-call and reasoning schemas as the internal agent wire model.
* Trusting ambient `OPENAI_BASE_URL` overrides from untrusted repository environments.

---

## Primary Sources

* [64bit/async-openai GitHub repository](https://github.com/64bit/async-openai)
* [async-openai on crates.io](https://crates.io/crates/async-openai)
* [async-openai API documentation on docs.rs](https://docs.rs/async-openai)
* [OpenAI Responses API reference](https://platform.openai.com/docs/api-reference/responses)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [genai Dossier](../genai/README.md)
* [Design Directory Index](../README.md)
