# Arize Phoenix

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Arize-ai/phoenix](https://github.com/Arize-ai/phoenix)
* **Access & License:** Server **Elastic License 2.0 (ELv2)** *(source-available, not OSI open-source)*; client packages (`arize-phoenix-otel`, `arize-phoenix-client`) and **OpenInference** instrumentors **Apache-2.0**
* **Language / Stack:** Python backend (FastAPI, Starlette, Strawberry GraphQL, SQLAlchemy), React + Relay frontend served as static assets on port `6006`, SQLite (`~/.phoenix/`) or PostgreSQL
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Arize Phoenix**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Arize-ai/phoenix` | SPDX `NOASSERTION` | release `arize-phoenix-v23.2.0` | stars `12,737` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Arize Phoenix packages LLM tracing, evaluation, and retrieval inspection into a single-container Python server that accepts OpenTelemetry spans using OpenInference conventions.

* **Single-process local mode:** Defaults to SQLite under `~/.phoenix/` for single-developer zero-egress operation, scaling to PostgreSQL for shared deployments.
* **Protocol endpoints:** Serves OTLP over HTTP (`/v1/traces`, port `6006`) and gRPC (port `4317`), a REST API (`/v1`), a GraphQL UI API, and a built-in MCP server (`/mcp`) so coding agents can query trace data directly.
* **Permissive client ecosystem:** While the server is ELv2, the OpenInference semantic convention specs and client libraries remain `Apache-2.0`.

---

## Architectural Trade-offs & Limitations

* **ELv2 server license conflict:** Elastic License 2.0 permits internal and local use but prohibits providing Phoenix to third parties as a hosted or managed service, making it incompatible with bundling, forking, or redistributing inside an `MIT OR Apache-2.0` core.
* **Python runtime dependency:** Running the Phoenix server requires a Python runtime or container image alongside compiled React static assets rather than native Rust embedding.
* **Convention divergence:** OpenInference defines attribute namespaces distinct from OpenTelemetry's `gen_ai.*` conventions (`open-telemetry/semantic-conventions-genai`), requiring explicit mapping if both ecosystems are targeted.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Much lighter operational footprint than ClickHouse-based platforms: one container or local process with SQLite storage gives interactive span inspection and a built-in `/mcp` endpoint.
* `Apache-2.0` OpenInference specifications provide clean interoperability without touching ELv2 server code.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh never bundles, vendors, or forks the ELv2 Phoenix server. Users who start their own local Phoenix instance can opt in to exporting `Apache-2.0` OpenInference-mapped or OTLP spans from `srx-telemetry` to `localhost:6006` or `localhost:4317`, or query it via `/mcp` behind `AgentPolicyGate`.
* **Native local trace storage:** Inside Sharbh, trace capture and offline SQL analysis run directly in Rust (`srx-telemetry` + `duckdb` inside `srx-index`) without spinning up a Python FastAPI/GraphQL service.
* **Clean-room license hygiene:** Core stays strictly `MIT OR Apache-2.0` by isolating all Phoenix interaction strictly at wire boundaries (OTLP and MCP).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds or redistributes ELv2-licensed server code inside Sharbh release artifacts or Cargo dependencies.
* Never adds a mandatory Python/FastAPI/React sidecar for local trace inspection.
* Prevents vendor-specific attribute drift by keeping `AdeSpanEvent` as the single internal schema and treating OpenInference mapping strictly as an optional exporter adapter.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
