# Opik (Comet)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [comet-ml/opik](https://github.com/comet-ml/opik) | [Opik Docs](https://www.comet.com/docs/opik/)
* **Access & License:** **`Apache-2.0`** (`comet-ml/opik`, covering backend, frontend UI, evaluation engine, Python SDK, and npm packages; full subdirectory `ee/` audit unverified at HEAD)
* **Language / Stack:** **Java** backend (Dropwizard, Jetty/Jersey/Jackson, JDBI, Liquibase, virtual threads, Guava `AsyncEventBus`), **Python** evaluator (Flask + Gunicorn), **React/TS** SPA (TanStack Query/Router, Zustand behind Nginx); stores: **ClickHouse** (`ReplacingMergeTree`), **MySQL**, **Redis Streams**, **MinIO/S3**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Opik** (Comet)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `comet-ml/opik` | SPDX `Apache-2.0` | release `2.5.7` | stars `23,676` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python SDK/CLI runners execute eval datasets and Docker Compose local stacks. |
| **TUI** | None | Browser-based observability console only. |
| **Desktop GUI** | None | Web SPA served behind Nginx. |
| **IDE** | Indirect | Traces emitted from Python/TS agents and OTLP clients edited in any IDE. |
| **Web** | Full | Primary Opik UI for nested agent traces, prompt versioning, LLM-as-a-judge evals, and cost charts. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Responsive web viewing only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Full `Apache-2.0` multi-service stack (`2.5.7`):** Open-sources backend, React UI, evaluator service, and Python/TS SDKs without the closed *Brainstore* trap found in Braintrust.
* **Heavy data-plane topology:** Self-hosting requires **ClickHouse + MySQL + Redis Streams + MinIO/S3 + Java Dropwizard + Python Flask + Nginx** (`7+` services).
* **OpenTelemetry compatibility:** Accepts standard `gen_ai.*` OTLP span exports directly from external runtimes like `srx-telemetry`.
* **LLM-as-a-judge & regression suites:** Scores agent reasoning chains, hallucination checks, and dataset diffs continuously in CI or production.

---

## Core Concepts and Technical Mechanisms

* **High-throughput span ingestion:** Uses Java virtual threads + Redis Streams + ClickHouse `ReplacingMergeTree` async inserts to handle large trace volumes cleanly.
* **End-to-end eval integration:** Connects nested production agent spans directly back to versioned prompt templates and CI evaluation datasets.
* **Self-hostable open transparency:** Avoids closed vendor control planes and opaque binary trace formats completely under `Apache-2.0`.

```mermaid
flowchart LR
    Agent["srx-telemetry (OTLP Opt-In)"] --> Java["Opik Java Backend (Dropwizard, Apache-2.0)"]
    Java --> Redis["Redis Streams"]
    Java --> MySql["MySQL + MinIO / S3"]
    Redis --> Ch["ClickHouse (ReplacingMergeTree)"]
    Java --> Py["Python Evaluator (Flask / Gunicorn)"]
    Ch --> Ui["React SPA (Traces + LLM Judge Evals)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `23,676` GitHub stars (`comet-ml/opik`, release `2.5.7`, pushed `2026-12-19`).
* **Self-hosted stack RAM:** Running Java + ClickHouse + MySQL + Redis + MinIO + Python + Nginx demands gigabytes of RAM — far exceeding solo laptop ADE budgets (`Unmeasured` exact minimal RSS).
* **Local query overhead vs. `duckdb`:** Zero-daemon JSONL/SQLite/DuckDB local traces inside Sharbh avoid network hops and Docker Compose overhead (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Multi-service ops & CVE surface:** Maintaining 7+ distinct runtime containers (JVM, ClickHouse, MySQL, Redis, Python, Nginx) multiplies patching burden for solo developers.
* **Prompt/secret egress risk:** Exporting unredacted agent spans sends code context and pasted secrets into ClickHouse/MySQL unless redacted locally before emit.
* **No raw-prompt-off default:** Sharbh mandates raw prompts OFF by default in telemetry, contrasting with trace-everything LLM SDK defaults.
* **Untrusted eval input:** External trace viewer data must never feed back into privileged agent prompts without taint tagging.

---

## Architectural Trade-offs and Limitations

* **Overkill for solo laptops:** Heavyweight cluster observability architecture unsuitable for embedding inside `srxd` (`<50 MB` idle RSS target).
* **No native ADE `ChangeId` store:** Tracks LLM spans independently of local Git/Jujutsu worktree diffs and Refinery merge queues.
* **Subdirectory audit caveat:** Full `ee/` licensing absence at HEAD should be confirmed periodically before enterprise self-hosting.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` open-source alternative to proprietary Braintrust with strong OTLP ingestion and nested trace/eval UX.
* Active release velocity (`v2.5.7`, `23,676` stars).

### How Sharbh Outperforms or Uses It

* **Optional OTLP `Interop` sink:** Team/cluster operators may export redacted `gen_ai.*` OTLP spans from `srx-telemetry` directly to a self-hosted Opik server (`ADR-0001`, `ADR-0006`, `FF-OBS-001`).
* **Zero-daemon local default:** Solo laptops write redacted `AdeSpanEvent` JSONL/SQLite/Parquet locally queried in-process by `duckdb` — zero ClickHouse/MySQL/Redis/JVM required (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Privacy-first defaults:** Raw prompts remain **OFF** by default, with strict host-side secret scrubbing before any OTLP export (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require ClickHouse, MySQL, Redis, MinIO, Java, and Python containers to inspect local agent traces.
* Never log unredacted raw prompts or bearer secrets by default.
* Never lock evaluation datasets behind closed proprietary trace stores.

---

## Primary Sources

* [comet-ml/opik Repository (`Apache-2.0`)](https://github.com/comet-ml/opik)
* [Opik Official Documentation](https://www.comet.com/docs/opik/)
* [Braintrust Dossier](../braintrust/README.md)

---

## Cross-References

* [Braintrust Dossier](../braintrust/README.md)
* [OpenRouter Dossier](../openrouter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
