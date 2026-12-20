# Opik (Comet)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [comet-ml/opik](https://github.com/comet-ml/opik)
* **Access & License:** **Apache-2.0** (`comet-ml/opik`, covering backend, frontend UI, evaluation engine, Python SDK, and npm packages; no `ee/` split reported in current public references, though full subdirectory audit of HEAD remains unverified)
* **Language / Stack:** Java backend (Dropwizard, Jetty/Jersey/Jackson, JDBI, Liquibase, virtual threads, Guava `AsyncEventBus`), Python evaluator service (Flask + Gunicorn), React/TypeScript SPA (TanStack Query/Router, Zustand behind Nginx); data stores: ClickHouse (`ReplacingMergeTree`, async inserts), MySQL, Redis (Streams), MinIO/S3
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Opik** (Comet)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `comet-ml/opik` | SPDX `Apache-2.0` | release `2.5.7` | stars `23,676` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Opik provides an end-to-end `Apache-2.0` LLM tracing, prompt management, and online/offline evaluation platform designed for high-throughput server ingestion.

* **Multi-service ingestion pipeline:** The Dropwizard Java backend uses virtual threads and async ClickHouse inserts (`ReplacingMergeTree`) backed by MySQL metadata, Redis Streams queues, and MinIO/S3 object storage.
* **Separate evaluation runtime:** Runs online and offline LLM-as-a-judge evaluators inside a dedicated Python Flask/Gunicorn microservice.
* **OpenTelemetry compatibility:** Accepts standard OTLP trace ingestion alongside its native Python/TS SDKs and React SPA frontend.

---

## Architectural Trade-offs & Limitations

* **Heaviest local footprint in Domain A:** Running JVM/Dropwizard + Python/Flask + React/Nginx + ClickHouse + MySQL + Redis + MinIO makes Opik unsuitable for embedding or auto-launching inside a local-first single-binary Rust ADE.
* **Multi-language build complexity:** Operating or troubleshooting the full stack spans Java, Python, TypeScript, and four separate stateful data systems.
* **No native Rust SDK:** Rust clients must target Opik over OTLP wire export rather than a first-party typed Rust SDK.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Full-stack `Apache-2.0` licensing across backend, UI, evaluator, and SDKs avoids the commercial `ee/` splits of Langfuse and the ELv2 server license of Arize Phoenix.
* ClickHouse `ReplacingMergeTree` async ingestion handles large shared evaluation and trace volumes in self-hosted enterprise clusters.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Organizations already running self-hosted Opik can point `srx-telemetry`'s optional OTLP exporter at their Opik collector behind `AgentPolicyGate`, `Cedar` policy checks, and the host egress proxy.
* **Zero-daemon local alternative:** Sharbh covers individual developer tracing, span search, and token/cost accounting locally via `srx-telemetry` JSONL/SQLite plus `duckdb` inside `srx-index`, requiring zero JVM, MySQL, Redis, ClickHouse, or MinIO processes.
* **Redaction enforced before egress:** Raw prompts and completions remain off by default and scrubbed prior to optional OTLP transmission.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles JVM, Flask, ClickHouse, MySQL, Redis, or MinIO runtimes into local Sharbh installations.
* Never makes remote evaluation servers a dependency for local coding, testing, or `VerificationEnvelope` gates.
* Keeps solo offline workflows fully functional when no external Opik cluster is reachable.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
