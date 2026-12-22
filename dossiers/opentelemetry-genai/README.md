# OpenTelemetry GenAI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [open-telemetry/semantic-conventions](https://github.com/open-telemetry/semantic-conventions) (GenAI split: `open-telemetry/semantic-conventions-genai`)
* **Access & License:** Open-source, **Apache-2.0** (`gen_ai.*` extracted from core at `v1.42.0` on June 12, 2026)
* **Language / Stack:** YAML schema managed by **OpenTelemetry Weaver**; Rust crates `opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OpenTelemetry GenAI (`gen_ai.*`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/semantic-conventions` | SPDX `Apache-2.0` | release `v1.46.0` | stars `706` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v1.46.0` (verified `2026-12-19`, `706` stars):** Reflects the `v1.42.0` (June 12, 2026) extraction of `gen_ai.*` into `open-telemetry/semantic-conventions-genai` under `Apache-2.0`.
* **Weaver schema toolchain:** Validates custom YAML extensions and live-checks emitted `OTLP` streams via `weaver registry check`.
* **Rust `0.33.x` crate change:** Removes inline `gen_ai.*` constants from `opentelemetry-semantic-conventions`, favoring explicit string adapter layers.
* **Development-tier status:** Only inherited core keys (`error.type`, `server.address`, `server.port`) hold Stable status while `gen_ai.*` iterates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | Environment | Routes opt-in `OTLP` exports to external collectors | Off by default (`AirgapLocal` JSONL/SQLite) |
| `OTEL_EXPORTER_OTLP_PROTOCOL` | Environment | Selects gRPC or HTTP/protobuf transport | Configured only on explicit user opt-in |
| `srx.policy_applied=true` | Span tag | Prevents duplicate token counting across hops | Stamped inside `AgentPolicyGate` |
| `gen_ai.usage.input_tokens` / `output_tokens` | Attribute | Standardized provider-neutral token counts | Mapped in `srx-telemetry` string adapter |
| `weaver registry check` | CI CLI | Validates YAML schema extensions | Optional telemetry schema CI gate |

---

## Developer Workflow Analysis

1. **Zero-egress local tracing:** `srx-*` workers emit typed `AdeSpanEvent` records scrubbed into local JSONL/SQLite with zero collector required.
2. **Opt-in `OTLP` export:** Teams running `Langfuse`, `Arize Phoenix`, `Opik`, or `Grafana` enable `OTEL_EXPORTER_OTLP_ENDPOINT` explicitly.
3. **Redaction before write:** Deterministic regex and exact-secret matching scrub spans before disk or network export, logging drop counts in `srx diag top`.
4. **No double counting:** `srx.policy_applied=true` keeps stacked proxy hops from inflating `gen_ai.usage.*` totals.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Vendor-neutral `Apache-2.0` contract (`v1.46.0`, `706` stars); accepted across `Langfuse`, `Phoenix`, `Opik`, and `OpenObserve`; keeps prompt/completion capture off by default; `Weaver` live-check validation. |
| **Weaknesses** | Development-tier `gen_ai.*` churn breaks schemas across minor bumps; Rust `0.33.x` stripped inline constants; wire spec ships zero redaction or policy guards. |
| **Opportunities** | Decouples Sharbh's internal `AdeSpanEvent` records from vendor observability SDKs with clean opt-in `OTLP` portability. |
| **Threats** | Prompt-payload leaks if content capture turns on accidentally; double-counted token usage across proxy hops; external collector egress violating `AirgapLocal`. |

### Strategic Takeaways

* **SO:** Map internal `AdeSpanEvent` structs through a single `srx-telemetry` `KeyValue` string adapter (`ADR-0006`) targeting `semconv-genai-dev`.
* **WO:** Default to offline JSONL/SQLite telemetry so solo users never deploy external collectors.
* **ST:** Keep raw prompt/completion capture off by default and scrub every span with regex plus exact-secret redaction before write or export.
* **WT:** Stamp `srx.policy_applied=true` on single-hop spans to stop duplicate token counting and isolate `0.33.x` constant churn.

---

## Competitive Positioning and TCO

| Dimension | `OTel GenAI` (`v1.46.0`) | Alternatives (Vendor SDKs, custom ad-hoc logs) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free open spec (`Apache-2.0`); bring any sink | Vendor SDKs lock teams to SaaS billing | Zero lock-in; local JSONL default |
| **Idle Footprint** | Schema only; minimal `srx-telemetry` exporter | Heavy multi-SDK deps bloat workers | Single adapter path |
| **Offline / Air-Gap** | Full via local JSONL/SQLite default | SaaS SDKs require outbound egress | `AirgapLocal` zero egress |
| **Extensibility** | Works with `Langfuse`, `Phoenix`, `Opik`, `Grafana` | Vendor-specific proprietary schemas | Explicit `KeyValue` string adapter |
| **Governance / License** | CNCF / `Apache-2.0` | Closed SaaS terms | `MIT` core + strict redaction |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Observability Engineer** | Compare models and cost across sinks | Vendor SDKs lock telemetry schemas | Low; standard `OTLP` export | Swap `Langfuse`/`Phoenix`/`Opik` freely |
| **Privacy-Minded Developer** | Debug latency without leaking prompts | Default SaaS tracing uploads source code | Zero; local JSONL default | Opt-in content capture + redaction |
| **Runtime Maintainer** | Survive rapid `gen_ai.*` key renames | Rust `0.33.x` stripped inline constants | Low behind `AdeSpanEvent` adapter | Single string-mapping boundary |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `OTLP` collector endpoint steals traces | Explicit user opt-in + TLS verification | Compromised collector config |
| **Tampering** | Proxy hops double-count or alter token totals | `srx.policy_applied=true` single-hop tag | External non-Sharbh proxy edits |
| **Repudiation** | Dropped telemetry hides policy/budget faults | Surface drop counters in `srx diag top` | Disk full drops local JSONL |
| **Information Disclosure** | Raw prompts, keys, or holdouts leak in spans | Content events off + deterministic redaction | Novel secret formats evade regex |
| **Denial of Service** | Unbounded span bursts stall collector or disk | Batched async export + bounded ring buffer | Heavy burst drops oldest spans |
| **Elevation of Privilege** | Collector credentials read by sandboxed worker | Keep `OTLP` exporter outside sandboxes | Host config leak |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Minor `gen_ai.*` rename breaks sink** | Low | High | Dashboard queries | `weaver registry check` | Update single `srx-telemetry` map |
| **Secret leaks into exported span** | Critical | Low | External OTLP sink | Exact-secret + regex scrubber | Drop field; rotate key; alert `diag top` |
| **Double-counted token spend** | Medium | Medium | Budget dashboards | `srx.policy_applied=true` check | Deduplicate at exporter boundary |
| **External collector unreachable** | Low | Medium | Opt-in export lane | Drop counter in `srx diag top` | Buffer bounded; keep local JSONL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | LLM framework authors, observability vendors, and platform engineering teams that standardize `OTLP` tracing and token accounting across models. |
| **Positioning & Messaging** | Positions as the vendor-neutral CNCF wire contract (`gen_ai.*`) for model identity, token metrics, and opt-in prompt capture. |
| **Distribution & Acquisition Channels** | Distributes `Apache-2.0` schemas (`v1.46.0`, 706 stars) via `open-telemetry/semantic-conventions`, `semantic-conventions-genai`, and OpenTelemetry `Weaver` CLI. |
| **Pricing, Packaging & Monetization** | Free open specification and `Weaver` schema tooling under `Apache-2.0`; commercial monetization occurs strictly in downstream collector vendors (`Undisclosed` per vendor). |
| **Sales Motion & Adoption Loop** | Standards-led adoption: teams emit `gen_ai.usage.*` spans over `OTEL_EXPORTER_OTLP_ENDPOINT`, validate with `weaver registry check`, and view traces externally. |
| **Ecosystem, Partnerships & Moats** | Deep ecosystem moat across `Langfuse`, `Arize Phoenix`, `Opik`, `OpenObserve`, `Grafana`, and Rust crates (`opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry`). |
| **Retention, Expansion & Risks** | Broad vendor support drives retention, while Development-tier schema churn and Rust `0.33.x` constant removals create upgrade friction (`Unmeasured` serialization overhead). |

### Sharbh Counter-GTM Playbook

* Adopt OpenTelemetry GenAI (`semconv-genai-dev`) as an attributed `Apache-2.0` `Foundation` schema inside `srx-telemetry` (`ADR-0006`) so teams keep full `OTLP` sink freedom.
* Insulate Sharbh from `0.33.x` constant removals via typed `AdeSpanEvent` records, one `KeyValue` string adapter, and `AirgapLocal` JSONL/SQLite defaults.
* Keep Sharbh's core `MIT` and wrap `OTLP` behind `srx-telemetry` rather than forking upstream, while `AgentPolicyGate` stamps `srx.policy_applied=true` and scrubs secrets before export.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Vendor-neutral `Apache-2.0` wire contract accepted across `Langfuse`, `Arize Phoenix`, `Opik`, `OpenObserve`, and standard `OTel` collectors.
* Keeps raw prompt/completion capture opt-in by default, aligning with privacy-first local tooling.

### How Sharbh Outperforms or Uses It
* **Pinned `Foundation` adapter (`ADR-0006`):** `srx-telemetry` maps internal typed `AdeSpanEvent` structs to explicit `KeyValue` string keys targeting `semconv-genai-dev`, isolating the workspace from `0.33.x` churn.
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
