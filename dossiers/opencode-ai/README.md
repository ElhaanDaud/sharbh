# `opencode-ai` (`packages/ai-rs/`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Access & License:** Open-source, **MIT** (`anomalyco/opencode` repository `LICENSE`)
* **Language / Stack:** **Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest 0.13` + `rustls 0.23` + `ring 0.17` + `rustls-platform-verifier 0.7` + `tokio 1.53` + `tokio-tungstenite 0.30`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`opencode-ai`** (`anomalyco/opencode`, `packages/ai-rs/`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,930` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embeddable Rust SDK powering CLI coding-agent loops and headless LLM calls. |
| **TUI** | Library | Async `tokio` streaming fits directly beneath terminal agent multiplexers. |
| **Desktop GUI** | Library | Supplies typed provider deltas, reasoning blocks, and usage events to desktop shells. |
| **IDE** | Library | Powers multi-provider coding completion and tool-calling streams inside `srx-llm`. |
| **Web** | Partial | HTTP/SSE transport works on server targets; browser callers use a proxy daemon. |
| **Mobile** | Indirect | Pure-Rust `rustls` stack compiles without `openssl-sys`, though mobile calls go via host daemon. |
| **Tablet** | Indirect | Shares mobile Rust library considerations without native system TLS C bindings. |
| **TV** | None | Library crate only. |

### Hidden Flags, Environment Variables, and Wrappers

* **`all-providers` Cargo feature:** Enables 38 gated provider modules (`openai`, `anthropic`, `google`, `amazon-bedrock`, `google-vertex`, `azure`, `deepseek`, `moonshot`, `zai`, `zai-coding-plan`, `openrouter`, `groq`, `fireworks`, `togetherai`, `xai`, `mistral`, and more).
* **Lean default feature set:** Compiles `rustls-ring`, `openai`, `anthropic`, `google`, `openai-compatible`, and `catalog` without pulling cloud SDK bloat.
* **`.from_env()` convenience vs `.no_auth()`:** `.from_env()` reads provider API keys directly from process environment variables; `.no_auth()` allows custom credential-injecting proxy transports.
* **`websocket` optional feature:** Pulls `tokio-tungstenite 0.30` with `rustls-tls-native-roots` for bidirectional streaming endpoints.

---

## Core Concepts & Technical Mechanisms

`opencode-ai` is the Rust port of `@opencode/ai`, organized as a three-crate workspace (`opencode-ai`, `opencode-ai-bench`, `opencode-ai-replay`) plus a `fuzz/` suite built directly for coding-agent workloads.

* **38-provider gated matrix:** Isolates each vendor wire protocol behind Cargo features so binaries compile only the exact labs and gateways they route.
* **Bundled `models.dev` catalog:** Embeds pricing, context limits, and capability metadata via the `catalog` feature for offline routing without runtime network fetches.
* **Multi-framing streaming:** Decodes SSE streams, AWS Bedrock binary event streams, and optional `websocket` frames into one unified delta event stream.
* **Agent-native primitives:** Models prompt caching markers, reasoning/thinking deltas, tool-call JSON fragments, and provider compaction calls as first-class Rust types.
* **Hardened lint configuration:** Enforces `unsafe_code = "deny"`, `await_holding_lock = "deny"`, `await_holding_refcell_ref = "deny"`, `dbg_macro = "deny"`, and `undocumented_unsafe_blocks = "deny"`.
* **Property-based & fuzz testing:** Exercises wire decoders with `tear-pbt` property-based tests and `fuzz/` targets to catch malformed SSE chunks and truncated JSON.
* **Deterministic replay (`opencode-ai-replay`):** Records and replays HTTP/SSE cassette fixtures so parser regressions run offline inside CI.
* **TLS hygiene by default:** Uses `reqwest 0.13` with `default-features = false`, `rustls-no-provider`, `ring 0.17`, and `rustls-platform-verifier 0.7`, avoiding `openssl-sys` and `native-tls`.
* **Benchmark crate (`opencode-ai-bench`):** Tracks streaming parser allocation and throughput independently of production binaries.
* **Edition 2024 baseline:** Declares `rust-version = "1.88"` and Rust Edition `2024`, fitting cleanly beneath Sharbh's `1.100.x` / rolling MSRV `1.92.0+` toolchain.

```mermaid
flowchart LR
    Agent["srx-agent"] --> Trait["srx-llm LlmTransport Trait"]
    Trait --> Adapter["opencode-ai (.no_auth() / Custom Transport)"]
    Adapter --> Catalog["models.dev Offline Catalog"]
    Adapter --> Replay["opencode-ai-replay Cassettes (CI)"]
    Adapter --> Proxy["Host Credential-Injecting Egress Proxy"]
    Proxy --> Providers["38 Feature-Gated Providers (rustls + ring)"]
```

---

## Release Notes and Feature Evolution

* **`anomalyco/opencode` (`v2.6.6`, verified `2026-12-20`, `234,617` stars):** Rapidly iterates the Rust `packages/ai-rs/` SDK alongside the TypeScript monorepo under `MIT`.
* **Pre-1.0 crate maturity (`0.1.1`):** Active signature churn requires exact git/version pinning inside `Cargo.lock` and one internal trait wrapper.
* **Streaming reliability upgrades:** Added `opencode-ai-replay` cassettes, `tear-pbt` harnesses, and `fuzz/` targets to harden malformed-chunk handling.
* **Bedrock & WebSocket parity:** Expanded beyond simple OpenAI SSE to include AWS Bedrock event streams and `tokio-tungstenite 0.30` bidirectional mode.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Feature `catalog` (default) | Cargo | Embeds offline `models.dev` metadata | Feeds `srx-llm` router cost/context tables |
| Feature `rustls-ring` (default) | Cargo | Uses `rustls 0.23` + `ring 0.17` TLS | Matches Sharbh `cargo-deny` allowlist (`no openssl-sys`) |
| Feature `all-providers` | Cargo | Enables all 38 provider modules | Off by default; enable per build profile |
| Feature `websocket` | Cargo | Pulls `tokio-tungstenite 0.30` | Optional behind `srx-llm` egress policy |
| `.from_env()` | Runtime API | Reads API keys from child `environ` | Forbidden in sandboxed worker processes |
| `.no_auth()` | Runtime API | Omits bearer header for proxy injection | Mandatory default via host egress proxy |

---

## Developer Workflow Analysis

1. **Trait selection:** `srx-llm` wraps exactly one `LlmTransport` backend (`opencode-ai`, `genai`, or `oi-kit`) behind a stable first-party trait.
2. **Offline catalog lookup:** `srx-llm` checks embedded `models.dev` metadata for context length, prompt-cache support, and token cost before dispatch.
3. **Proxy-injected transport:** Calls leave `.no_auth()` and traverse Sharbh's host egress proxy, which injects scoped provider bearer tokens outside worker memory.
4. **Cassette regression tests:** Streaming parser upgrades run against `opencode-ai-replay` cassettes offline in CI with zero live API spend.

---

## Empirical Metrics and Benchmarks

* **Monorepo snapshot:** `234,617` GitHub stars on `anomalyco/opencode`, release `v2.6.6`, pushed `2026-12-20`, SPDX `MIT`.
* **Provider breadth:** `38` feature-gated providers listed under `all-providers` inside `crates/opencode-ai/Cargo.toml`.
* **Parser latency & RSS:** Dedicated `opencode-ai-bench` crate exists upstream, but comparative RSS and tokens/sec numbers against `genai` and `oi-kit` inside `srx-llm` remain `Unmeasured` until ADR benchmarking completes.

---

## Security Posture, CVEs, and User Pain Points

* **Static lint posture:** Workspace enforces `unsafe_code = "deny"` and `await_holding_lock = "deny"`, eliminating memory-safety and lock-across-await deadlocks.
* **CVEs and advisories:** No standalone NVD CVE entries disclosed specifically for `packages/ai-rs/` as of `2026-12-20`; track `reqwest`, `rustls`, and `tokio-tungstenite` advisories via `cargo-audit` / `osv-scanner`.
* **Env-var secret leakage (pain point):** Convenience `.from_env()` encourages storing long-lived API keys inside worker environments readable via `/proc/<pid>/environ`.
* **Pre-1.0 churn (pain point):** Frequent `0.1.x` API breaks inside the fast-moving `opencode` monorepo break unpinned downstream builds.
* **Double-SDK bloat (pain point):** Workspaces linking both `opencode-ai` and `genai`/`async-openai` duplicate TLS stacks and diverge on reasoning/cache event semantics.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Purpose-built for coding agents (prompt caching, reasoning deltas, compaction); `38` gated providers; `MIT` license; `rustls`-only default; `unsafe_code = "deny"`; `tear-pbt` + `fuzz/` + replay cassettes. |
| **Weaknesses** | Pre-1.0 (`0.1.1`) rapid API churn inside a larger monorepo; `.from_env()` defaults encourage secret-in-env patterns; `websocket` adds separate `rustls-tls-native-roots` root handling. |
| **Opportunities** | Offline `models.dev` catalog plus replay cassettes align directly with Sharbh's deterministic CI and `AirgapLocal`-safe routing; single clean `LlmTransport` adapter inside `srx-llm`. |
| **Threats** | Breaking refactors in `anomalyco/opencode` forcing heavy rebase/fork maintenance; competing mature crates (`genai`, `oi-kit`) winning ADR selection if `opencode-ai` stays unstable. |

### Strategic Takeaways

* **SO:** Benchmark `opencode-ai` against `genai` and `oi-kit` as the single `Foundation` backend behind `srx-llm`'s `LlmTransport` trait.
* **WO:** Disable `.from_env()` in worker crates and route all calls via `.no_auth()` through the host credential-injecting egress proxy.
* **ST:** Pin exact crate versions/revs and maintain offline `opencode-ai-replay` cassettes so upstream churn never breaks CI silently.
* **WT:** Keep a clean fork path inside `adr/` if pre-1.0 breaking changes exceed maintenance budgets.

---

## Competitive Positioning and TCO

| Dimension | `opencode-ai` (`packages/ai-rs`) | `genai` | Goose `oi-kit` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT OR Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core wrapping one backend |
| **Idle Footprint** | Library only (`Unmeasured`) | Library only (`Unmeasured`) | Library only (`Unmeasured`) | `<40 MB` `srx-agent` + `srx-llm` |
| **Offline / Air-Gap** | Bundled `models.dev` catalog | Local Ollama/OpenAI-compat | Local OpenAI-compat | `AirgapLocal` + local weights |
| **Extensibility** | `38` gated providers + WS + Bedrock | Broad provider adapters | MCP/Goose-focused | Single `LlmTransport` trait |
| **Governance / Maturity** | Pre-1.0 (`0.1.1`), strong lints/fuzz | Published crates.io releases | Tied to Goose releases | Pinned rev + replay CI suite |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ADE Runtime Engineer** | Stream reasoning, cache hits, and tool calls across 30+ providers cleanly. | Generic chat SDKs drop cache markers and Bedrock event frames. | Moderate; rewriting provider codecs if swapping SDKs. | Single `LlmTransport` trait backed by coding-agent-native primitives. |
| **Security Architect** | Prevent worker processes from holding raw provider API keys. | `.from_env()` leaks bearer secrets into child `environ`. | Low when injecting headers at host egress proxy. | `.no_auth()` proxy mode + zero `openssl-sys` TLS stack. |
| **CI Maintainer** | Test SSE/WebSocket streaming parsers offline with zero API cost. | Flaky live mocks miss subtle chunk-boundary bugs. | Low; replay cassettes are static fixture files. | `opencode-ai-replay` + `tear-pbt` deterministic offline gates. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local proxy impersonates TLS endpoint for model API. | `rustls` + `rustls-platform-verifier` enforces host trust roots. | `websocket` feature uses `rustls-tls-native-roots`; unify verifier. |
| **Tampering** | Malicious provider SSE stream exploits parser UB or panic. | `unsafe_code = "deny"`, `tear-pbt`, and `fuzz/` targets. | Pre-1.0 updates need continuous fuzzing on new formats. |
| **Repudiation** | Model call occurs without linked cost or token receipt. | Structured usage events returned from streaming decoders. | SDK omits persistent `srx-audit.db` hash-chained logging. |
| **Information Disclosure** | Provider API key leaks via `/proc/<pid>/environ` or panic logs. | Supports `.no_auth()` for host proxy header injection. | Default `.from_env()` still exists in public API surface. |
| **Denial of Service** | Unbounded SSE chunk or runaway stream exhausts worker RAM. | Async `tokio` streaming with typed chunk decoding. | Requires bounded `srx-llm` budgets and 5-breaker guards. |
| **Elevation of Privilege** | Unsafe C TLS library (`openssl-sys`) introduces RCE surface. | Pure-Rust `rustls` + `ring` default; zero `openssl-sys`. | Transitive `ring` assembly needs `cargo-deny` exception tracking. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Pre-1.0 upstream API break** | Medium | High | Build failure on dependency bump | CI `cargo check` / pinned `Cargo.lock` | Pin rev; adapt inside single `srx-llm` wrapper. |
| **Worker `.from_env()` secret leak** | Critical | Medium | Provider API key compromise | Static lint + `srx-sandbox` empty env | Enforce `.no_auth()` + host egress proxy injection. |
| **Malformed SSE chunk panic** | High | Low | Aborted coding turn | `tear-pbt` + `fuzz/` + replay suite | Add failing chunk to cassette; upgrade pinned crate. |
| **Stale embedded `models.dev` pricing** | Low | High | Slightly off cost estimate | Catalog version check / `srx-llm` sync | Refresh catalog snapshot via explicit offline-safe sync. |
| **TLS root mismatch on `websocket`** | Medium | Low | Failed WSS handshake on corp proxy | Connection error diagnostic | Standardize on `rustls-platform-verifier` across transports. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust agent runtime engineers, security architects, and CI maintainers building pure-Rust multi-provider coding loops without `openssl-sys`. |
| **Positioning & Messaging** | Coding-agent-native Rust Edition 2024 SDK (`MIT`, `0.1.1` inside `v2.6.6`) with prompt caching, reasoning deltas, `38` providers, and replay cassettes. |
| **Distribution & Acquisition Channels** | `anomalyco/opencode` monorepo (`234,930` stars, `packages/ai-rs/`), Cargo git dependencies, and bundled offline `models.dev` catalog metadata. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source SDK funded by upstream `OpenCode` ecosystem development; standalone crate monetization remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-cost Cargo adoption via lean default features (`rustls-ring`, `openai`, `anthropic`, `google`, `catalog`) expands to `all-providers` and `opencode-ai-replay` CI. |
| **Ecosystem, Partnerships & Moats** | `#![deny(unsafe_code)]`, `tear-pbt` property tests, `fuzz/` targets, AWS Bedrock framing, and `models.dev` data build high engineering trust. |
| **Retention, Expansion & Risks** | Pre-1.0 `0.1.1` API churn, `.from_env()` secret exposure, `websocket` root-cert mismatch, and `Unmeasured` RSS vs `genai` and `oi-kit` challenge adoption. |

### Sharbh Counter-GTM Playbook

* **Attribution and wrapper story:** Adopt `opencode-ai` as a top `Foundation` candidate behind `srx-llm`'s single `LlmTransport` trait, preserving full `MIT` attribution and `#![deny(unsafe_code)]` hygiene.
* **Fallback hedge and governance:** Pin exact Cargo revisions in `Cargo.lock`, forbid `.from_env()` in workers, force `.no_auth()` through the host egress proxy, and track `ring` under `cargo-deny` alongside `opencode-ai-replay` cassettes.
* **Boundary messaging:** Sharbh wraps one selected transport (`opencode-ai`, `genai`, or `oi-kit`) behind `LlmTransport` rather than forking prematurely or linking duplicate TLS stacks.

---

## How Sharbh Surpasses or Uses This

### What Makes `opencode-ai` Effective Today

* Engineered specifically for coding agents with prompt caching, reasoning deltas, provider compaction, WebSocket transport, offline `models.dev` metadata, and `opencode-ai-replay` cassettes.
* Strong Rust hygiene: `unsafe_code = "deny"`, `rustls`-only default, `await_holding_lock = "deny"`, `tear-pbt`, and fuzz targets.

### How Sharbh Outperforms or Uses It

* **Top candidate single `LlmTransport` backend in `srx-llm` (`Foundation`):** Links exactly one SDK (selected via ADR against `genai` and `oi-kit`), never duplicating provider stacks.
* **Host-injected auth only:** Calls `.no_auth()` and routes traffic through Sharbh's credential-injecting egress proxy, keeping bearer keys out of worker memory and `/proc/<pid>/environ`.
* **Deterministic replay & budget ledger:** Pairs `opencode-ai-replay` cassettes with offline CI gates and connects `catalog` pricing metadata to `srx-kernel.db` circuit breakers and cost-per-clean-task telemetry.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never enables `.from_env()` secret lookups inside sandboxed worker processes.
* Never links `opencode-ai` simultaneously with `genai` or `async-openai` in production binaries.
* Never enables `native-tls` or `openssl-sys` inside the workspace dependency tree.

---

## Primary Sources

* [anomalyco/opencode GitHub repository (`packages/ai-rs/`)](https://github.com/anomalyco/opencode)
* [OpenCode Releases (`v2.6.6`)](https://github.com/anomalyco/opencode/releases)
* [models.dev Model Capability Catalog](https://models.dev/)

---

## Cross-References

* [OpenCode Core Dossier](../opencode/README.md)
* [models.dev Dossier](../models-dev/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8B, 17.1, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
