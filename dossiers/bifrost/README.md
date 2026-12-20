# Bifrost (`maximhq/bifrost`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [maximhq/bifrost](https://github.com/maximhq/bifrost)
* **Access & License:** Open-source, **Apache-2.0** (core gateway; enterprise SSO/control-plane editions tagged separately)
* **Language / Stack:** Go HTTP gateway (`github.com/maximhq/bifrost/core`), pure in-memory config store, multi-provider LLM router, and centralized `MCP` gateway
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bifrost** (`maximhq/bifrost`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `maximhq/bifrost` | SPDX `Apache-2.0` | release `ent-v2.9.2-base` | stars `10,552` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bifrost (`maximhq/bifrost`) is a Go-based LLM and `MCP` gateway serving as a unified control plane for model routing, virtual-key governance, caching, and tool-call filtering.

* **Unified multi-provider routing:** Proxies 35+ AI providers (OpenAI, Anthropic, AWS Bedrock, Google Vertex, Ollama, and others) behind OpenAI- and Anthropic-compatible HTTP APIs.
* **Go concurrency model:** Avoids Python GIL/event-loop bottlenecks using native Go goroutines and mutex-guarded in-memory config stores (`sync.RWMutex`).
* **Virtual Keys governance:** Issues tenant-scoped Virtual Keys enforcing per-team budgets, rate limits, cost tracking, and explicit provider/model allowlists.
* **Adaptive load balancing and failover:** Distributes requests across multiple API keys with automatic exponential-backoff failover when hitting `429` or `5xx` upstream errors.
* **Exact and semantic caching:** Serves repeated or semantically equivalent prompts from cache to reduce API spend and tail latency.
* **Complexity Router:** Sends simpler prompts to smaller, cheaper models while escalating complex tasks to frontier endpoints.
* **First-class `MCP` gateway:** Aggregates upstream `MCP` servers speaking `STDIO`, `HTTP`, `SSE`, or in-process handlers behind one governed control plane.
* **Per-key `MCP` tool allowlists:** Filters visible `tools/list` entries and authorizes individual `tools/call` requests per Virtual Key.
* **Code Mode optimization:** Batches repetitive `MCP` tool cycles to reduce round-trip token overhead.
* **Centralized audit logging:** Records model usage, latency, budgets, and `MCP` tool executions for enterprise compliance reviews.
* **Embeddable Go SDK:** Runs as a standalone binary, Docker/Kubernetes service, or library via `github.com/maximhq/bifrost/core`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Standalone Go server binary and Docker image configured via JSON/env flags. |
| TUI | None | No terminal UI multiplexer; logs structured HTTP/gateway telemetry. |
| Desktop GUI | None | No native desktop app. |
| IDE | None | Integrates indirectly via OpenAI-compatible base URLs and `MCP` endpoints. |
| Web | Full | Ships a built-in web dashboard for Virtual Keys, provider keys, budgets, and logs. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Release tag note:** Upstream tags include enterprise-aligned base markers such as `ent-v2.9.2-base`; verify edition license scope before deploying optional enterprise plugins.
* **Drop-in base URL override:** Works with existing OpenAI/Anthropic SDKs simply by redirecting `OPENAI_BASE_URL` or `ANTHROPIC_BASE_URL` to the Bifrost endpoint.
* **Deployment options:** Distributed via `npx`, Go binary, Docker Hub images, and Helm charts for Kubernetes clusters.
* **Observability exports:** Exposes OpenTelemetry metrics/traces for Prometheus, Grafana, and Maxim evaluation dashboards.

---

## Architecture

```mermaid
flowchart LR
  Client["Agents / Sharbh srx-llm"] --> VK["Virtual Key Auth and Budgets"]
  VK --> Cache["Exact / Semantic Cache"]
  Cache --> Router["Complexity Router + Key Failover"]
  Router --> LLM["35+ LLM Providers (OpenAI / Anthropic / Bedrock / Ollama)"]
  VK --> MCPGate["MCP Allowlist Filter + Audit Log"]
  MCPGate --> UpMCP["Upstream MCP Servers (STDIO / HTTP / SSE)"]
```

* Bifrost consolidates LLM API failover and `MCP` tool authorization into one Go network hop designed primarily for multi-user team deployments.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `10,552` GitHub stars, release `ent-v2.9.2-base`, pushed `2026-12-19`, license `Apache-2.0`.
* **Upstream latency claims:** Public Bifrost docs report sub-200 microsecond internal proxy overhead (down to ~11 µs in synthetic microbenchmarks) and 5,000+ RPS throughput; Sharbh has not independently reproduced those numbers inside this workspace.
* **Single-laptop trade-off:** Running a separate Go daemon adds local loopback hops and duplicate memory overhead compared to in-process Rust `reqwest` + `rustls` routing.

---

## Architectural Trade-offs, Security & User Pain Points

* **Extra local daemon on solo laptops:** Deploying an out-of-process Go gateway adds supervision complexity, listening ports, and memory footprint unnecessary for single-user machines.
* **Duplicate resilience state:** Running Bifrost in front of `srx-llm` duplicates retries, cooldown timers, and circuit breakers unless one layer explicitly disables retry amplification.
* **No ADE-native context:** External HTTP gateways lack visibility into Sharbh's `Cedar` taint labels, Task DAG priority, or `srx-oracle` verification barriers.
* **Enterprise vs OSS tag clarity:** Release tags like `ent-v2.9.2-base` mix open-core naming with `Apache-2.0` base releases, requiring careful supply-chain verification when adopting plugins.
* **Semantic cache staleness:** Aggressive semantic caching can return stale code completions or violate tenant isolation if cache keys omit repo/context hashes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers a fast `Apache-2.0` Go team gateway avoiding Python supply-chain pitfalls associated with legacy proxies like `LiteLLM`.
* Unifies Virtual Key budgets, multi-provider failover, semantic caching, and `MCP` tool allowlists in one deployable service.
* Supports drop-in OpenAI/Anthropic wire compatibility with minimal client migration effort.

### How Sharbh Outperforms or Uses It
* **Optional team `Interop` endpoint:** Organizations already operating Bifrost configure it inside Sharbh's user-global provider settings behind `AgentPolicyGate` and disable duplicate client-side retries.
* **Native pure-Rust routing locally:** Solo developers need zero external Go proxy. `srx-llm` implements multi-key pinning, fallback ladders, and 5 SQLite circuit breakers directly in Rust.
* **Integrated `Cedar` + `TrustRank` policy:** Sharbh binds model routing and `MCP` tool calls directly to workspace taint state and Task DAG priority inside `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory Go gateway daemon for single-machine development.
* No uncoordinated duplicate retry and circuit-breaker loops across proxy and client layers.
* No reliance on external HTTP caches unaware of repository revision or taint metadata.

---

## Primary Sources

* [maximhq/bifrost GitHub repository](https://github.com/maximhq/bifrost)
* [Bifrost official documentation](https://www.getbifrost.ai/)
* [Maxim AI engineering overview of Bifrost](https://www.getmaxim.ai/)

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [Portkey Gateway Dossier](../portkey-gateway/README.md)
* [LiteLLM Dossier](../litellm/README.md)
* [Design Directory Index](../README.md)
