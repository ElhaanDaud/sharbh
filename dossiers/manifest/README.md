# Manifest

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [mnfst/llm-gateway](https://github.com/mnfst/llm-gateway) *(renamed from `mnfst/manifest`, self-hosted gateway and dashboard)*
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **TypeScript** (**NestJS 11** backend, **SQLite** via TypeORM, web dashboard)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mnfst/llm-gateway` | SPDX `MIT` | release `manifest@6.34.1` | stars `7,715` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local startup and configuration commands for the self-hosted server. |
| **TUI** | None | No terminal live-cost monitor or log viewer. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No inline cost badges or editor integration. |
| **Web** | Full | Browser dashboard displays spend, tokens, model usage, latency, and call payloads. |
| **Mobile** | None | No native iOS or Android app. |
| **Tablet** | None | No dedicated iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

---

## Core Concepts and Technical Mechanisms

* **Local-first observability:** Manifest tracks token counts, model latency, error rates, and exact cost in a local SQLite store. Teams keep prompt and cost telemetry on self-hosted machines.
* **OTLP ingestion:** Manifest accepts OpenTelemetry Protocol (`OTLP`) traces and GenAI semantic attributes (`gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`). Any instrumented agent can stream spans into the dashboard.
* **OpenAI-compatible proxy:** An HTTP proxy sits in front of multiple model vendors. Developers swap the base URL without agent code changes.
* **Per-call payload audit:** Manifest logs request and response bodies for both success and error states. Operators debug malformed tool calls and unexpected charges.
* **Budget alerts and fallbacks:** Spend limits notify operators before runaway agent loops drain budgets. Fallback rules shift traffic to backup models on errors or rate limits.

---

## Architectural Trade-offs and Limitations

* **NestJS and ORM footprint:** NestJS 11 and TypeORM consume heavy RAM for a local developer daemon.
* **Single-node SQLite lock contention:** High-concurrency multi-agent telemetry bursts contend on write locks inside TypeORM.
* **No local-model runtime:** Manifest routes external HTTP traffic only and lacks native local inference.
* **Broad payload storage risk:** Full-body request and response logs can expose API keys and source secrets if unredacted.
* **Web-only UI:** Developers must switch to a browser window instead of a TUI or ADE view.

---

## How Sharbh Surpasses or Uses This

### What Makes Manifest Effective Today

* Combines local-first SQLite cost ownership with standard `OTLP` trace ingestion under an `MIT` license.
* Tracks token spend per call, model, and API key instead of coarse monthly invoices.
* Adds budget alerts and fallback routes behind one OpenAI-compatible endpoint.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Low-RSS `OTLP` collector:** `srxd` ingests `OTLP` gRPC and HTTP spans natively in Rust with minimal memory overhead.
* **Unified router and budget gate:** `srx-router` enforces hard per-task token caps, circuit breakers, and fallback policy before dispatch.
* **Redacted local store:** Sharbh strips detected secrets before disk writes and keeps traces encrypted at rest.
* **Multi-surface cost HUD:** Live spend, latency, and quota gauges appear across CLI, TUI, Desktop GUI, Web, Mobile, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Node.js, NestJS, and TypeORM runtime overhead for local telemetry collection.
* Unredacted full-body prompt retention without secret detection filters.
* Browser-only dashboards isolated from terminals, worktrees, and diff reviews.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
