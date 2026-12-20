# Langfuse

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [langfuse/langfuse](https://github.com/langfuse/langfuse)
* **Access & License:** **MIT** core + commercial `ee/` *(acquired by ClickHouse in January 2026)*
* **Language / Stack:** TypeScript monorepo (Turborepo): `web` (Next.js App Router, React, tRPC, REST), `worker` (Node.js/Express, BullMQ), `packages/shared` (Zod); data stores: PostgreSQL (Prisma), ClickHouse (modern releases such as 25.12+), Redis/Valkey, S3-compatible object storage
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Langfuse**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langfuse/langfuse` | SPDX `NOASSERTION` | release `v4.101.0` | stars `38,844` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Langfuse is an open-core LLM observability, prompt management, and evaluation platform built around dual OLTP/OLAP storage.

* **Dual storage architecture:** Uses ClickHouse for high-throughput trace, span, and observation analytics alongside PostgreSQL (via Prisma) for transactional metadata, prompt versions, and datasets, coordinated with Redis/Valkey queues (BullMQ) and S3 object storage.
* **OTLP ingestion:** Exposes `/api/public/otel` for OpenTelemetry trace ingestion, enabling external runtimes to stream `gen_ai.*` spans without a vendor-specific SDK.
* **Async evaluations:** Runs LLM-as-a-judge evaluators, dataset experiments, and prompt-version comparisons in the Node.js worker tier.
* **Open-core boundary:** Core features are `MIT`, while commercial Enterprise Edition modules reside under `/ee/`, `/web/src/ee/`, `/worker/src/ee/`, and `/packages/shared/src/server/ee/` requiring a paid license key. Following the January 2026 ClickHouse acquisition, maintainers stated the `MIT` core and self-hosting remain open.

---

## Architectural Trade-offs & Limitations

* **Heavy multi-service footprint:** Operating Next.js web, Node worker, PostgreSQL, ClickHouse, Redis/Valkey, and S3-compatible storage makes Langfuse impractical to bundle or run inside a local-first single-binary desktop/CLI ADE.
* **No first-party Rust SDK:** Rust clients must rely on generic OTLP exporters (`tracing-opentelemetry` / `opentelemetry-otlp`) or community OpenAPI-generated crates (`langfuse-client-base`).
* **Commercial `ee/` split and acquisition watch:** Enterprise governance code sits outside `MIT`, and post-acquisition alignment with ClickHouse is a long-term roadmap dependency for hosted/enterprise tiers.
* **Egress risk if pointed at cloud:** Sending raw prompt/span bodies to hosted Langfuse violates zero-egress local-first requirements unless explicitly opted into with redaction enabled.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature web UI and ClickHouse-backed OLAP queries for teams operating shared multi-user trace archives, prompt registries, and async evaluation pipelines.
* Standard `/api/public/otel` endpoint allows clean decoupling via OpenTelemetry rather than proprietary client libraries.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Teams with an existing self-hosted Langfuse stack can configure `srx-telemetry` to export redacted `gen_ai.*` OTLP spans to `/api/public/otel` across Sharbh's host egress proxy and `Cedar` policy gate.
* **Local-first telemetry without 5 external daemons:** Solo developers get zero-daemon local tracing, token/cost tracking, and analytical querying inside Sharbh using local JSONL/SQLite plus `duckdb` inside `srx-index` — fitting inside a fraction of Langfuse's memory footprint.
* **Prompt-capture privacy by default:** Sharbh emits metadata-only spans unless content capture is explicitly enabled, applying regex and exact-secret scrubbing before any bytes leave the host.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles PostgreSQL, ClickHouse, Redis/Valkey, MinIO/S3, or Node.js servers into the core ADE runtime.
* Never depends on proprietary `/ee/` directories or vendor-specific Rust SDK wrappers.
* Keeps all local diagnostics, cost circuit breakers, and trace inspection fully operational offline when Langfuse is absent.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
