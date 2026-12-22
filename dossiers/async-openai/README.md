# `async-openai` (`64bit/async-openai`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [64bit/async-openai](https://github.com/64bit/async-openai)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Tokio, `reqwest`, `serde`, `tower`, optional WASM target)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`async-openai`** (`64bit/async-openai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `64bit/async-openai` | SPDX `MIT` | release `async-openai-v0.43.0` | stars `2,050` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Library crate only; callers build separate binaries. |
| **TUI** | None | No terminal user interface. |
| **Desktop GUI** | None | No desktop shell. |
| **IDE** | None | No editor extension or `LSP` server. |
| **Web** | Partial | Optional `WASM` compilation for client-side HTTP calls; no hosted UI. |
| **Mobile** | None | No iOS or Android app. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Environment variables:** `OPENAI_API_KEY`, `OPENAI_ADMIN_KEY`, `OPENAI_BASE_URL`, and `OPENAI_ORG_ID` configure the default `OpenAIConfig` builder.
* **Cargo feature flags:** `byot` bypasses strict response structs; `native-tls` vs `rustls` switches the underlying `reqwest` TLS backend.
* **Community wrappers:** Third-party crates wrap `async-openai` for Azure OpenAI, vLLM, and LiteLLM endpoints via `OPENAI_BASE_URL` overrides.

---

## Core Concepts & Technical Mechanisms

`async-openai` provides unofficial typed `Rust` bindings for the `OpenAI` `REST`, `SSE`, and `WebSocket` APIs plus `OpenAI`-compatible local servers.

* **Granular `Cargo` feature flags:** Splits compilation across `responses`, `realtime`, `realtime-types`, `chat-completion`, `audio`, `image`, `embedding`, `fine-tuning`, `batch`, `file`, `vectorstore`, `assistant`, and `administration`.
* **Builder-pattern requests:** Uses typed `*Args` structs such as `CreateResponseArgs` to construct validated request payloads before serialization.
* **Unified `Responses API` client:** Exposes `client.responses()` for OpenAI's stateful multi-turn agentic endpoint beyond legacy `Chat Completions`.
* **Multimodal `Realtime` bindings:** Supports `WebSocket` client-server events and ephemeral client secrets through the `realtime` feature flag.
* **Bring Your Own Types (`byot`):** Lets callers substitute custom `serde` structs for request and response payloads when upstream schemas drift.
* **Automatic backoff retries:** Retries non-streaming requests and multipart forms with exponential backoff on `HTTP 429` rate limits.
* **`Server-Sent Events` streaming:** Streams incremental token deltas over `Tokio` async streams for `Chat Completions` and `Responses` calls.
* **`tower` middleware hooks:** Integrates with `tower` layers for custom tracing, headers, or circuit breakers on outbound `HTTP` requests.
* **`WebAssembly` target support:** Compiles selected client modules to `WASM` for browser or edge hosts that omit native `TLS` stacks.
* **Configuration layer:** Reads `OpenAIConfig` defaults from env vars (`OPENAI_BASE_URL`) and supports overrides for local proxies.
* **Single-vendor type hierarchy:** Encodes `OpenAI`-specific error objects, tool-call shapes, and reasoning-token fields directly in the public API.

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

## Release Notes and Feature Evolution

* **`async-openai-v0.43.0` (`2,050` stars, pushed `2026-12-16`):** Active `MIT` release covering `Responses API`, `Realtime` WebSockets, `byot`, `tower`, and `13+` Cargo feature gates.
* **Schema-churn adaptation:** Added `byot` feature flag to work around rapid OpenAI API field drift and OpenAI-compatible proxy differences.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` strictly to prevent duplicate LLM HTTP/TLS stacks inside `srx-llm`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OPENAI_API_KEY` / `OPENAI_ADMIN_KEY` | Auth | Default `OpenAIConfig` credentials | OS keychain in `srx-llm` |
| `OPENAI_BASE_URL` / `OPENAI_ORG_ID` | Endpoint | Custom proxy / compatible server URL | Explicit pinned config (no repo env trust) |
| `byot` | Cargo feature | Custom `serde` payload escape hatch | Unified internal `srx-llm` IR |
| `rustls` / `native-tls` | Cargo feature | Underlying `reqwest` TLS backend | Single shared `rustls` + `HTTP/3` stack |
| `responses` / `realtime` | Cargo feature | Endpoint module gating | First-party multi-provider trait |

---

## Developer Workflow Analysis

1. **Enable features:** Caller picks feature flags (`responses`, `chat-completion`, `realtime`, `byot`) in `Cargo.toml`.
2. **Build requests:** Code configures `OpenAIConfig` and typed `*Args` builders (`CreateResponseArgs`) with optional `tower` retry layers.
3. **Stream deltas:** `Tokio` stream decodes `SSE` chunks or `WebSocket` events straight into `OpenAI`-shaped structs.
4. **Sharbh approach:** Routes `OpenAI`, `Anthropic`, `Gemini`, `Bedrock`, and local engines through one multi-provider `srx-llm` boundary with shared `rustls` + `HTTP/3`, credential sealing, and prompt-cache affinity.

---

## Empirical Metrics and Benchmarks

* **Measured upstream benchmarks:** Upstream publishes no official latency, memory, or throughput benchmarks (`Unmeasured` runtime overhead).
* **Dependency & scope baseline:** `v0.43.0` carries `2,050` GitHub stars and isolates endpoints behind `13+` Cargo feature flags to trim compile time and binary size.
* **Redundancy cost:** Adding `async-openai` beside a multi-provider crate duplicates `reqwest`, TLS configuration, SSE parsing, and retry logic inside one workspace.

---

## Security Posture, CVEs, and User Pain Points

* **OpenAI-only wire schema (pain point):** Lacks native `Anthropic Messages`, `Google Gemini`, `AWS Bedrock`, and local `GGUF` provider adapters.
* **Fast schema churn (pain point):** Rapid OpenAI API revisions break strict `serde` deserialization until maintainers release a new minor version or callers enable `byot`.
* **Duplicate TLS and HTTP stacks:** Mixing `async-openai` with another LLM client creates conflicting `reqwest` and `rustls` dependency versions in `Cargo.lock`.
* **Proxy incompatibility:** OpenAI-compatible servers (`vLLM`, `Ollama`, `llama.cpp`) frequently diverge on optional fields, triggering deserialization failures on non-`byot` builds.
* **Security & CVE status:** No high-profile CVEs are publicly tracked against `64bit/async-openai`; risk focuses on dependency bloat and unvalidated `OPENAI_BASE_URL` redirects if untrusted repos set env vars.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` typed Rust bindings (`2,050` stars, `v0.43.0`); `Responses`/`Realtime` coverage; `byot` escape hatch and `tower` middleware. |
| **Weaknesses** | Single-vendor OpenAI wire schema; strict `serde` breaks on proxy field drift; duplicates `reqwest`/`rustls` when paired with multi-provider crates. |
| **Opportunities** | Keeping one unified multi-provider `srx-llm` boundary covering cloud and local endpoints over a single `rustls` + `HTTP/3` transport. |
| **Threats** | `Cargo.lock` duplication (`reqwest`/`rustls` skew) and credential leaks via untrusted repo `OPENAI_BASE_URL` overrides. |

### Strategic Takeaways

* **SO:** Standardize all providers (`OpenAI`, `Anthropic`, `Gemini`, `Bedrock`, local `GGUF`) behind one `srx-llm` client (`FF-LLM-003`).
* **WO:** Keep strict `serde` drift isolated inside per-provider adapters—never leak OpenAI-only types into `srx-agent`.
* **ST:** Exclude `async-openai` from Sharbh's workspace to maintain one audited `rustls` + `HTTP/3` transport (`ADR-0001`, `ADR-0006`).
* **WT:** Ignore ambient `OPENAI_BASE_URL` overrides from untrusted repositories unless explicitly approved by user config.

---

## Competitive Positioning and TCO

| Dimension | `async-openai` (`MIT`) | Multi-Provider (`genai`) | `Sharbh` (`srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (excluded redundant) | Permissive evaluation | `MIT` core (`$0`) | Single SDK |
| **Cargo Footprint** | Extra `reqwest`/`rustls` | Single multi-provider | Shared `rustls` + `HTTP/3` | Minimal lockfile |
| **Offline / Air-Gap** | `OPENAI_BASE_URL` override | Multi-local adapters | Full `AirgapLocal` default | Zero leak risk |
| **Provider Breadth** | OpenAI-wire only | Multi-vendor | Cloud + local `GGUF` | Vendor-neutral |
| **Sharbh Status** | **Disqualified** (redundant) | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Inference Eng** | Call multiple cloud/local models. | OpenAI-only structs force glue code. | Low; wrap in unified trait. | Single multi-provider `srx-llm`. |
| **Security Engineer** | Seal provider creds against SSRF. | Ambient `OPENAI_BASE_URL` redirects. | Zero; pinned config default. | Host credential-injecting egress proxy. |
| **Build Maintainer** | Keep `Cargo.lock` lean & fast. | Duplicate `reqwest`/`rustls` trees. | Zero; single HTTP transport. | Unified `rustls` + `HTTP/3` client. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted repo sets rogue `OPENAI_BASE_URL`. | Env var override design. | Ignore untrusted repo env vars. |
| **Tampering** | Proxy omits fields, breaking strict `serde`. | `byot` custom structs. | Tolerant adapter layer in `srx-llm`. |
| **Repudiation** | Disputed API spend or retry loop. | `tower` tracing hook. | Exact token/cost ledger in `srx-audit.db`. |
| **Information Disclosure** | `OPENAI_API_KEY` sent to redirected URL. | Manual URL check. | Sealed host egress proxy per origin. |
| **Denial of Service** | `429` retry storm stalls agent turn. | Exponential backoff. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | `OPENAI_ADMIN_KEY` exposed to worker. | Separate env var. | Never pass admin keys into sandboxes. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **API key leaked via rogue `OPENAI_BASE_URL`** | Critical | Medium | Credential theft | Egress allowlist | Pin endpoint origin in egress proxy. |
| **Strict `serde` breaks on API/proxy drift** | Medium | High | Failed model call | Decode error | Flexible internal IR in `srx-llm`. |
| **Duplicate `reqwest`/`rustls` versions** | Low | High | Slow builds / CVE skew | `cargo-deny` | Single shared HTTP transport crate. |
| **Vendor lock to OpenAI-only tool schema** | High | Medium | Hard Anthropic/Gemini swap | Refactor cost | Vendor-neutral `srx-llm` IR. |
| **Retry storm on sustained `HTTP 429`** | Medium | Medium | Hung agent session | Timeout / budget | Persistent SQLite circuit breakers. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust backend and CLI developers who target OpenAI APIs (`Responses`, `Realtime`, `Chat Completions`) or OpenAI-compatible local inference proxies. |
| **Positioning & Messaging** | Presents itself as complete, strongly-typed `MIT` Rust bindings with granular Cargo feature gates (`13+` modules) and `byot` schema escape hatches. |
| **Distribution & Acquisition Channels** | Organic distribution through `64bit/async-openai` (`2,050` stars, `async-openai-v0.43.0`), `crates.io`, `docs.rs`, and `OPENAI_BASE_URL` proxy guides. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source crate; users pay third-party LLM API token bills (`Undisclosed` maintainer sponsorship or commercial backing). |
| **Sales Motion & Adoption Loop** | Pure `cargo add async-openai` developer pull: callers configure `OPENAI_API_KEY`, pick feature flags, and stream SSE or WebSocket deltas via `Tokio`. |
| **Ecosystem, Partnerships & Moats** | Broad coverage of OpenAI endpoints (`responses`, `realtime`, `batch`, `vectorstore`), `tower` middleware hooks, and optional WASM compilation. |
| **Retention, Expansion & Risks** | Single-vendor OpenAI wire types break multi-provider swaps; strict `serde` fails on proxy field drift; adding beside multi-provider crates duplicates `reqwest` and `rustls`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `async-openai` `Disqualified` to remove redundant `reqwest`/`rustls` dependency trees, single-vendor schema lock-in, and ambient `OPENAI_BASE_URL` redirect exposure.
* **Migration to `MIT` pure-Rust Sharbh crates:** Route OpenAI, Anthropic, Gemini, Bedrock, and local `GGUF` endpoints through one `MIT` `srx-llm` boundary (`FF-LLM-003`, `ADR-0001`, `ADR-0002`, `ADR-0006`).
* **Auditability & governance counter-messaging:** Enforce one shared `rustls` plus `HTTP/3` egress proxy, sealed keychain credentials, `5` SQLite circuit breakers, and `srx-audit.db` cost ledgers (`ADR-0003`–`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Complete, `MIT`-licensed typed Rust bindings covering Responses, Realtime, audio, batches, and vector stores.
* Granular feature flags and `byot` escape hatches reduce compile friction for pure OpenAI-wire tools.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `async-openai` from its `MIT` core workspace to avoid duplicate LLM HTTP stacks inside `srx-llm` (`ADR-0001`, `ADR-0006`).
* **Multi-provider native client:** `srx-llm` builds on one multi-provider boundary (evaluating `genai` and `opencode-ai` designs) that covers OpenAI, Anthropic, Gemini, Bedrock, and local endpoints uniformly (`ADR-0002`, `ADR-0004`, `FF-LLM-003`).
* **Unified `rustls` + HTTP/3 transport:** One shared HTTP client enforces strict TLS roots, credential sealing, and prompt-cache affinity across every provider (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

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

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [genai Dossier](../genai/README.md)
* [Design Directory Index](../README.md)
