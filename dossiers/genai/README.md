# `genai`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [jeremychone/rust-genai](https://github.com/jeremychone/rust-genai)
* **Access & License:** Open-source, dual **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** (`tokio`, `reqwest`, `serde`) native-protocol multi-provider LLM client
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`genai`** (`jeremychone/rust-genai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jeremychone/rust-genai` | SPDX `Apache-2.0` | release `vid-0060-start` | stars `979` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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
* **Permissive leaf-crate fit:** Dual `MIT OR Apache-2.0` licensing aligns cleanly with Sharbh's `Apache-2.0` core and Cargo license allowlist.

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

## Release Notes and Feature Evolution

* **`vid-0060-start` (verified `2026-12-19`, `975` stars):** Sustains active `MIT OR Apache-2.0` Rust development covering `11+` native and OpenAI-compatible provider families.
* **Static-dispatch `Adapter` layer:** Uses `genai::adapter::Adapter` and `AdapterDispatcher` to translate `ChatRequest` payloads into native vendor schemas.
* **Dynamic resolver hooks:** Separates `AuthResolver` (runtime key lookup) and `ServiceTargetResolver` (endpoint/model overrides) from client construction.
* **Unified SSE streaming:** Normalizes multi-turn messages, tool calls, thought signatures, and deltas into `ChatStream` / `StreamChunk` iterators.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ClientBuilder` / `ClientConfig` | Rust API | Configures `reqwest` pooling and resolver hooks | Wrapped once inside `srx-llm` |
| `AuthResolver` | Hook | Intercepts API-key lookup per request | Bound to host egress proxy tokens |
| `ServiceTargetResolver` | Hook | Overrides endpoint URL, auth, and model | Routes local `Ollama`/`llama-server` calls |
| Provider env vars (`OPENAI_API_KEY`, etc.) | Environment | Fallback key lookup when resolver absent | Blocked in sandboxed `srx-agent` workers |
| `reqwest` TLS feature (`rustls`) | Cargo build | Selects TLS library for outbound HTTP | CI `cargo tree` forbids `openssl-sys` |

---

## Developer Workflow Analysis

1. **Single-backend selection:** Sharbh benchmarks `genai` against `opencode-ai` (`packages/ai-rs`) and `oi-kit` before pinning one `LlmTransport` inside `srx-llm`.
2. **Local target routing:** `ServiceTargetResolver` points local requests to loopback `Ollama`, `llama-server`, or `OMLX` without mutating global env vars.
3. **Proxy-injected auth:** `AuthResolver` keeps raw API keys out of worker processes, passing requests through Sharbh's credential-injecting egress proxy.
4. **Unified stream consumption:** `srx-agent` consumes normalized `StreamChunk` deltas and records sanitized `AdeSpanEvent` spans.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT OR Apache-2.0` Rust crate (`975` stars); `11+` native/compatible providers; static-dispatch `Adapter` design; pluggable `AuthResolver` and `ServiceTargetResolver`; zero forced agent loop. |
| **Weaknesses** | Trails vendor launches on niche features (prompt-cache breakpoints, Bedrock event streams, Realtime WS); lacks built-in egress proxy, redaction, cassette replay, or `models.dev` catalog. |
| **Opportunities** | Candidate lightweight `LlmTransport` inside `srx-llm` that replaces `async-openai` for OpenAI-compatible local servers. |
| **Threats** | Duplicate HTTP stacks if paired with `opencode-ai` or `oi-kit`; transitive `openssl-sys` creep via `reqwest` defaults; unpinned vendor schema changes. |

### Strategic Takeaways

* **SO:** Wrap `genai` behind `LlmTransport` (`ADR-0002`) so callers stay independent of vendor SDK structs and errors.
* **WO:** Pair with pinned `models.dev` snapshots for context limits, pricing tables, and capability flags.
* **ST:** Force `rustls` via CI `cargo tree` checks and route every call through Sharbh's host credential-injecting egress proxy.
* **WT:** Select exactly one `LlmTransport` crate via ADR shootout instead of shipping overlapping LLM HTTP SDKs.

---

## Competitive Positioning and TCO

| Dimension | `genai` (`jeremychone/rust-genai`) | Alternatives (`opencode-ai`, `oi-kit`, `async-openai`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | Free OSS; multiple SDKs raise upkeep cost | One lean `LlmTransport` crate |
| **Idle Footprint** | Minimal HTTP library (`0 MB` in `srxd`) | `opencode-ai` covers more providers (`38–42`) | Confined inside `srx-llm` worker |
| **Offline / Air-Gap** | Routes cleanly to loopback local servers | Same for OpenAI-compatible clients | `AirgapLocal` zero-egress default |
| **Extensibility** | `11+` providers + `AuthResolver`/`ServiceTargetResolver` | `async-openai` OpenAI-only | Single trait with cassette replay |
| **Governance / License** | `MIT OR Apache-2.0` | Permissive OSS mix | `MIT` core + `rustls` only |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **LLM Runtime Engineer** | Call cloud and local APIs through one crate | Vendor SDKs force different request types | Low behind `LlmTransport` trait | `AdapterDispatcher` + local loopback |
| **Security Architect** | Keep API keys out of agent worker processes | Env-var key reads expose secrets to prompts | Low via `AuthResolver` hook | Host egress proxy injection |
| **Platform Maintainer** | Avoid duplicate TLS and HTTP stacks | Multiple LLM SDKs bloat `Cargo.lock` | Low after ADR single-stack choice | One pinned crate + `rustls` gate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Redirected base URL sends keys to rogue server | Strict `ServiceTargetResolver` + trust gate | Compromised user config file |
| **Tampering** | Modified HTTP response injects fake tool calls | `rustls` TLS + `serde` + `AgentPolicyGate` | Malicious upstream API reply |
| **Repudiation** | Unlogged provider call hides token spend | Emit `AdeSpanEvent` + 5 SQLite cost breakers | External direct HTTP bypass |
| **Information Disclosure** | Raw API keys leaked to worker env or logs | `AuthResolver` + egress proxy + redaction | Provider logs prompt server-side |
| **Denial of Service** | Slow SSE stream or hang exhausts worker pool | Request timeouts + bounded stream buffers | Upstream provider rate-limit storm |
| **Elevation of Privilege** | Transitive `openssl-sys` or unsafe FFI enters | CI `cargo tree` `rustls`-only + `#![deny(unsafe_code)]` | Unchecked upstream crate update |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Vendor schema breaks SSE parser** | Medium | Medium | One provider stream | Cassette replay test suite | Fall back to alternate provider or patch |
| **Missing vendor-specific feature** | Low | High | Cache/Bedrock/WS lane | Feature matrix audit | Select richer ADR backend if required |
| **Transitive `openssl-sys` pulled in** | Medium | Low | Cross-compile / TLS policy | CI `cargo tree` check | Disable default features; pin `rustls` |
| **Env-var key read inside sandbox** | High | Low | Secret exposure risk | Sandbox strips API key env | Inject auth solely in egress proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems engineers and agent runtime maintainers who need one HTTP client across cloud and local LLM endpoints without forced prompt frameworks. |
| **Positioning & Messaging** | Positions `genai` (`jeremychone/rust-genai`, `979` stars) as a zero-panic, static-dispatch `Adapter` crate that covers `11+` providers with `AuthResolver` and `ServiceTargetResolver` hooks. |
| **Distribution & Acquisition Channels** | Distributes as a pure-Rust library crate through `crates.io`, `docs.rs`, and GitHub (`vid-0060-start`, pushed `2026-12-19`) for direct `Cargo.toml` inclusion. |
| **Pricing, Packaging & Monetization** | Ships as `$0` dual-licensed (`MIT OR Apache-2.0`, GitHub SPDX `Apache-2.0`) open-source library software; paid support or cloud tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Library-first bottom-up adoption: add `genai` via Cargo, call `Client::new()` with model-prefix routing (`exec_chat_stream`), and customize auth or loopback targets. |
| **Ecosystem, Partnerships & Moats** | Builds on `tokio`, `reqwest`, and `serde` to serve `OpenAI`, `Anthropic`, `Gemini`, `Ollama`, `DeepSeek`, `Groq`, and `OpenRouter`; zero agent loop keeps scope lean. |
| **Retention, Expansion & Risks** | Trails vendor-specific features (prompt-cache breakpoints, Bedrock streams, WS Realtime), lacks `models.dev` metadata or cassette replay, and risks `openssl-sys` via `reqwest`. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Credit `genai` inside `srx-llm` strictly behind Sharbh's `LlmTransport` trait (`ADR-0002`), so `srxd`, `srx-agent`, and `srx-ui` stay free of vendor structs. Layer credential-injecting egress proxies, `AirgapLocal`, and `AdeSpanEvent` telemetry above the trait.
* **Permissive fork and shootout hedge:** Maintain a fallback path across `opencode-ai` (`packages/ai-rs`) and Goose `oi-kit` via an ADR shootout. Enforce `rustls`-only via CI `cargo tree`, `#![deny(unsafe_code)]`, and cassette replay under Sharbh's `MIT` umbrella.
* **Boundary against a premature fork:** Wrap `genai` rather than fork early so upstream `11+` provider adapters and `AuthResolver`/`ServiceTargetResolver` fixes land cleanly. Sharbh owns policy, redaction, and `models.dev` snapshots above the boundary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Dual `MIT OR Apache-2.0` Rust crate with clean static-dispatch `Adapter` design, dynamic `AuthResolver` / `ServiceTargetResolver` hooks, and narrow leaf-crate scope.
* Covers OpenAI-compatible local servers natively, rendering `async-openai` redundant.

### How Sharbh Outperforms or Uses It

* **Candidate `Foundation` inside `srx-llm` only (`ADR-0002`):** Wrapped strictly behind Sharbh's `LlmTransport` trait so `srxd`, `srx-agent`, and `srx-ui` never depend on `genai` types directly.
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
