# OpenTelemetry GenAI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [open-telemetry/semantic-conventions](https://github.com/open-telemetry/semantic-conventions) (GenAI split: `open-telemetry/semantic-conventions-genai`)
* **Access & License:** Open-source, **Apache-2.0** (`gen_ai.*` extracted from core at `v1.42.0` on June 12, 2026)
* **Language / Stack:** YAML schema managed by **OpenTelemetry Weaver**; Rust crates `opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OpenTelemetry GenAI (`gen_ai.*`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/semantic-conventions` | SPDX `Apache-2.0` | release `v1.46.0` | stars `706` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenTelemetry GenAI (`v1.46.0` core ref / `semconv-genai-dev` split) standardizes vendor-neutral telemetry attributes, span names, and token metrics for LLM calls, agent loops, and `MCP` tool executions over `OTLP`.

* **Repository split (`v1.42.0`, June 12, 2026):** Extracted `gen_ai.*` definitions into `open-telemetry/semantic-conventions-genai` so AI conventions iterate rapidly without blocking stable core OpenTelemetry releases.
* **OpenTelemetry Weaver schema tooling:** Manages YAML registry definitions, validates emitted `OTLP` payloads via live-checks, and generates documentation and language bindings.
* **Rust `0.33.x` crate breakage:** `opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants, so Rust callers must not couple business logic directly to generated constants.
* **Identity attributes:** Standardizes `gen_ai.operation.name`, `gen_ai.provider.name`, `gen_ai.request.model`, and `gen_ai.response.model`.
* **Token accounting:** Tracks `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens` uniformly across providers.
* **Span naming convention:** Formats spans as `{gen_ai.operation.name} {gen_ai.request.model}` (for example `chat claude-sonnet`).
* **Opt-in content events:** Keeps raw prompt and completion payloads off by default to prevent secret, PII, and holdout leakage.
* **Stability tier:** Nearly all `gen_ai.*` keys remain **Development** stability; only inherited core keys (`error.type`, `server.address`, `server.port`) are stable.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | OpenTelemetry **Weaver** CLI validates YAML schemas and live-checks OTLP streams. |
| TUI | None | Schema/spec project; metrics surface inside `srx diag top` or external sinks. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | None | Not an IDE plugin. |
| Web | None | Visualized externally in `Langfuse`, `Arize Phoenix`, `Opik`, `OpenObserve`, or `Grafana`. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Standard OTLP config:** `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` route optional external exports without vendor SDKs.
* **Weaver registry checks:** `weaver registry check` validates custom YAML extensions against upstream `semconv-genai-dev` dependencies.
* **Single-hop deduplication:** Sharbh stamps `srx.policy_applied=true` so stacked gateways never double-count `gen_ai.usage.*` tokens.
* **Offline local default:** Ships local JSONL/SQLite telemetry only unless the user explicitly enables an external OTLP collector.

---

## Architecture

```mermaid
flowchart LR
  Worker["srx-* Workers (Emit Typed AdeSpanEvent)"] --> Adapter["srx-telemetry Exporter (Explicit KeyValue Strings)"]
  Adapter --> Scrub["Deterministic Regex + Exact-Secret Redaction"]
  Scrub --> Local["Offline Default: Local JSONL / SQLite"]
  Scrub --> OTLP["Opt-In OTLP Sink (Langfuse / Phoenix / Opik)"]
  Local --> Diag["srx diag top (Dropped-Telemetry Counters)"]
```

* Decoupling typed internal `AdeSpanEvent` records from the pinned `semconv-genai-dev` string adapter insulates the workspace from `0.33.x` constant removals and minor-version churn.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `706` GitHub stars, release `v1.46.0`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`open-telemetry/semantic-conventions`).
* **Stability fact:** Only core attributes (`error.type`, `server.address`, `server.port`) hold Stable status; `gen_ai.*` remains Development tier.
* **Benchmark note:** Sharbh contains no measured serialization overhead comparison between local JSONL span logging and batched `OTLP` gRPC export.

---

## Architectural Trade-offs, Security & User Pain Points

* **Rapid Development-tier churn:** Key names, agent span schemas, and `MCP` attributes change incompatibly across minor revisions.
* **Missing Rust constants:** `opentelemetry-semantic-conventions 0.33.x` removed inline `gen_ai.*` constants, breaking crates that hard-imported them.
* **Prompt-payload leak risk:** Enabling raw prompt/completion capture leaks API keys, PII, or `srx-oracle` holdout tests into logs and cloud sinks.
* **No built-in redaction or policy:** The spec defines wire schema only; scrubbing, sampling, and egress gates stay the application's job.
* **Double-counting hazard:** Multi-hop proxies emit duplicate `gen_ai.usage.*` totals without `srx.policy_applied=true` coordination.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Vendor-neutral `Apache-2.0` wire contract accepted across `Langfuse`, `Arize Phoenix`, `Opik`, `OpenObserve`, and standard `OTel` collectors.
* Keeps raw prompt/completion capture opt-in by default, aligning with privacy-first local tooling.

### How Sharbh Outperforms or Uses It
* **Pinned `Foundation` adapter:** `srx-telemetry` maps internal typed `AdeSpanEvent` structs to explicit `KeyValue` string keys targeting `semconv-genai-dev`, isolating the workspace from `0.33.x` churn.
* **Zero-egress redaction default:** Prompt/response capture stays off; deterministic regex plus exact-secret matching scrubs spans before disk or OTLP export, surfacing drop counts in `srx diag top`.
* **Single emission path:** Workers avoid per-vendor SDKs and stamp `srx.policy_applied=true` to stop duplicate token counting.

### Structural Weaknesses Sharbh Refuses to Inherit
* No core domain crates coupled to unstable `gen_ai.*` constants in `opentelemetry-semantic-conventions`.
* No default capture of raw prompts, completions, secrets, or holdouts.
* No mandatory external OTLP collector for offline local coding.

---

## Primary Sources

* [open-telemetry/semantic-conventions GitHub repository](https://github.com/open-telemetry/semantic-conventions)
* [open-telemetry/semantic-conventions-genai repository](https://github.com/open-telemetry/semantic-conventions-genai)
* [OpenTelemetry Weaver tooling](https://github.com/open-telemetry/weaver)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
