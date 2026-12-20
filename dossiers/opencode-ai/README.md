# `opencode-ai` (`packages/ai-rs/`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Access & License:** Open-source, **MIT** (`anomalyco/opencode` repository `LICENSE`)
* **Language / Stack:** **Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest 0.13` + `rustls 0.23` + `ring 0.17` + `rustls-platform-verifier 0.7` + `tokio 1.53` + `tokio-tungstenite 0.30`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`opencode-ai`** (`anomalyco/opencode`, `packages/ai-rs/`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,617` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`opencode-ai` is the Rust port of `@opencode/ai`, structured as a three-crate workspace (`opencode-ai`, `opencode-ai-bench`, `opencode-ai-replay`) plus a `fuzz/` suite. It delivers a schema-first multi-provider AI SDK engineered directly for coding-agent workloads:

* **Broad gated provider matrix:** Ships feature-gated provider definitions across major labs, cloud gateways, and OpenAI/Anthropic-compatible endpoints (**38 providers** listed in `all-providers` inside `crates/opencode-ai/Cargo.toml` / README, spanning `openai`, `anthropic`, `google`, `amazon-bedrock`, `google-vertex`, `azure`, `deepseek`, `moonshot`, `zai`, `zai-coding-plan`, `openrouter`, `groq`, `fireworks`, `togetherai`, `xai`, `mistral`, and more; default features stay lean with `rustls-ring`, `openai`, `anthropic`, `google`, `openai-compatible`, and `catalog`).
* **Bundled `models.dev` catalog:** Embeds structured capability/pricing/context metadata via the `catalog` feature for offline routing without hitting external metadata endpoints.
* **Zero-copy & multi-framing streaming:** Handles SSE, AWS Bedrock event streams, and WebSocket transport (`websocket` feature), plus prompt caching, reasoning deltas, and provider compaction primitives.
* **Hardened lints & verification:** Enforces `unsafe_code = "deny"`, `await_holding_lock = "deny"`, `await_holding_refcell_ref = "deny"`, `dbg_macro = "deny"`, and `undocumented_unsafe_blocks = "deny"` at workspace level; tests wire parsers via **`tear-pbt`** property-based testing, `fuzz/` targets, and **`opencode-ai-replay`** cassette fixtures.
* **TLS hygiene by default:** Configures `reqwest` with `default-features = false` + `rustls-no-provider` + `ring` + `rustls-platform-verifier` (avoiding `openssl-sys`). The optional `websocket` feature pulls `tokio-tungstenite 0.30` with `rustls-tls-native-roots` (`Cargo.toml:45`).

---

## Architectural Trade-offs & Limitations

* **Pre-1.0 API surface (`0.1.1`):** Rapid iteration inside `anomalyco/opencode` means breaking signature updates occur frequently; pinning revisions and isolating behind Sharbh's `LlmTransport` trait is mandatory.
* **MSRV & Edition 2024 floor:** Declares `rust-version = "1.88"` in `Cargo.toml:9` (SemVer equivalent to Sharbh's `1.88.0` floor, matching `rmcp 3.15.x`) and Rust **Edition 2024**.
* **Credential env convenience:** Default `.from_env()` reads provider keys directly from process environment variables—which conflicts with Sharbh's rule that worker processes never hold long-lived API keys in `environ`.
* **ADR selection pending:** Evaluated head-to-head against **`genai`** (`MIT OR Apache-2.0`) and Goose's **`oi-kit`** (`Apache-2.0`) so Sharbh links **exactly one** `LlmTransport` implementation inside `srx-llm`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Specifically built for coding agents rather than generic chatbots—already includes prompt caching, reasoning blocks, provider compaction, WebSocket mode, `models.dev` catalog metadata, and `opencode-ai-replay` deterministic cassettes.
* Strongest Rust hygiene in its category: `#![deny(unsafe_code)]`, `rustls`-only default, `await_holding_lock = "deny"`, `tear-pbt`, and fuzz targets.

### How Sharbh Outperforms or Uses It
* **Top candidate single `LlmTransport` backend owned exclusively by `srx-llm` (`Foundation`):**
  * Uses `.no_auth()` / custom transport plumbing routed exclusively through Sharbh's **host credential-injecting egress proxy**, keeping bearer tokens out of `/proc/<pid>/environ` and worker memory.
  * Keeps default Cargo features minimal (enabling additional providers only as needed) and pins exact crate versions/revs in `Cargo.lock`.
  * Pairs `opencode-ai-replay` cassette patterns with Sharbh's CI regression suite so parser/streaming updates run deterministically offline.
  * Connects `catalog` metadata to Sharbh's model router and cost/circuit-breaker accounting in `srx-kernel.db` (without leaking unreviewed network fetches when offline).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never permits `opencode-ai`'s default `.from_env()` secret lookups inside sandboxed worker processes.
* Never links `opencode-ai` simultaneously with `genai` or `async-openai` in the production binary graph.
* Never enables `native-tls` or `openssl-sys` inside the workspace dependency tree.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
