# OpenTelemetry GenAI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [open-telemetry/semantic-conventions](https://github.com/open-telemetry/semantic-conventions)
* **Access & License:** **Apache-2.0** (`open-telemetry/semantic-conventions-genai`, extracted from core at v1.42.0 on June 12, 2026)
* **Language / Stack:** Schema/YAML (OpenTelemetry Weaver); Rust `opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OpenTelemetry GenAI (`gen_ai.*`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/semantic-conventions` | SPDX `Apache-2.0` | release `v1.46.0` | stars `706` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenTelemetry GenAI defines a vendor-neutral telemetry schema for model invocations, agent loops, tool calls, and MCP interactions over standard OTLP transports.

* **Repository split (v1.42.0, June 12, 2026):** Core OpenTelemetry removed `gen_ai.*` definitions from the main semantic-conventions repository and moved them to `open-telemetry/semantic-conventions-genai` (`semconv-genai-dev`) so the GenAI working group can iterate independently without breaking stable core releases.
* **Rust crate impact (`0.33.x`):** `opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants from the core crate surface, so Rust callers can no longer rely on stable generated constants from that crate for GenAI span keys.
* **Key attributes and events:**
  * Operation and model identity: `gen_ai.operation.name`, `gen_ai.provider.name`, `gen_ai.request.model`, `gen_ai.response.model`.
  * Token accounting: `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`.
  * Span naming convention: `{gen_ai.operation.name} {gen_ai.request.model}`.
  * Opt-in prompt/response content events designed to keep sensitive payloads off by default for privacy and secret-handling compliance.
* **Stability tier:** Almost all `gen_ai.*` attributes remain at **Development** stability; only inherited core attributes (`error.type`, `server.address`, `server.port`) are stable.

---

## Architectural Trade-offs & Limitations

* **Schema churn:** Development-tier `gen_ai.*` keys, agent spans, and MCP attribute names can change incompatibly between minor releases.
* **Missing Rust constants:** Because `opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants, coupling application code directly to generated crate constants creates compile-time breakage on crate upgrades.
* **Privacy exposure if misconfigured:** Recording raw prompts, tool outputs, or completion payloads on spans risks leaking secrets, PII, or holdout test material into logs and external sinks.
* **No local storage or policy engine:** The specification standardizes wire shape only; redaction, sampling, budget accounting, and sink routing remain the host application's responsibility.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an Apache-2.0, vendor-neutral attribute and OTLP contract accepted by external sinks (Langfuse, Arize Phoenix, Opik, OpenObserve, and standard OpenTelemetry collectors).
* Separates opt-in content events from structural token, model, and latency metadata, matching privacy-first local telemetry requirements.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Sharbh emits `gen_ai.*` spans from `srx-telemetry` behind a pinned schema adapter targeting `semconv-genai-dev`.
* **Typed internal model decoupled from `0.33.x` churn:** Internal workers emit typed `AdeSpanEvent` records; only the exporter layer in `srx-telemetry` maps those fields to explicit `KeyValue` string keys, isolating the workspace from stripped `opentelemetry-semantic-conventions 0.33.x` constants and minor-version schema shifts.
* **Zero-egress and redaction by default:** Prompt and response capture stays off by default. Before serialization to local JSONL or optional OTLP sinks, `srx-telemetry` runs deterministic regex and exact-secret-match scrubbing and tracks dropped-telemetry counters surfaced in `srx diag top`.
* **Single emission path:** Workers do not embed per-vendor telemetry SDKs; the `srx.policy_applied=true` marker prevents duplicate counting across `AgentPolicyGate` hops.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never binds core domain crates to unstable `gen_ai.*` constants from `opentelemetry-semantic-conventions`.
* Never enables raw prompt or completion payload capture by default, preventing secret leakage into local traces, CRDT history, or distillation datasets.
* Keeps external OTLP export strictly optional so solo local workflows run offline with local JSONL/SQLite telemetry only.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
