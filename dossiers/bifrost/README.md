# Bifrost (`maximhq/bifrost`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [maximhq/bifrost](https://github.com/maximhq/bifrost)
* **Access & License:** Open-source, **Apache-2.0** (core gateway; enterprise SSO/control-plane editions tagged separately)
* **Language / Stack:** Go HTTP gateway (`github.com/maximhq/bifrost/core`), pure in-memory config store, multi-provider LLM router, and centralized `MCP` gateway
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bifrost** (`maximhq/bifrost`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `maximhq/bifrost` | SPDX `Apache-2.0` | release `ent-v2.9.2-base` | stars `10,576` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Drop-in base URL override:** Works with existing OpenAI/Anthropic SDKs by redirecting `OPENAI_BASE_URL` or `ANTHROPIC_BASE_URL` to the Bifrost endpoint.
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

## Release Notes and Feature Evolution

* **Verified snapshot (`ent-v2.9.2-base`, pushed `2026-12-19`):** Upstream `maximhq/bifrost` holds `10,552` GitHub stars under `Apache-2.0` core (enterprise plugins/SSO tagged separately).
* **Unified `LLM` + `MCP` gateway:** Proxies `35+` LLM providers behind OpenAI/Anthropic APIs while aggregating `STDIO`, `HTTP`, and `SSE` `MCP` servers behind one control plane.
* **Go concurrency architecture:** Uses goroutines and `sync.RWMutex` in-memory config stores to avoid Python GIL and event-loop bottlenecks.
* **Governance and cost routing:** Adds Virtual Keys with budgets, rate limits, Complexity Router, adaptive `429`/`5xx` failover, exact/semantic caching, and per-key `MCP` tool allowlists.
* **Code Mode and observability:** Batches repetitive `MCP` cycles and exports OpenTelemetry metrics/traces to Prometheus, Grafana, and Maxim dashboards.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` | SDK env | Redirects compatible clients straight to Bifrost HTTP endpoint. | Set in user-global config behind `AgentPolicyGate` only. |
| Virtual Keys | Auth/budget | Enforces per-team budgets, rate limits, and model/provider lists. | Keep keys in OS keyrings; never expose to untrusted workspaces. |
| `MCP` tool allowlists | Governance | Filters `tools/list` and gates `tools/call` per Virtual Key. | Secondary team gate; `Cedar` + `TrustRank` remain primary locally. |
| Complexity Router / cache | Routing | Routes simple prompts cheaply and caches exact/semantic replies. | Confirm cache isolation accounts for repo revision and taint state. |
| `ent-v2.9.2-base` Docker/Helm | Deployment | Runs Go server, web dashboard, and OTel exports on Kubernetes. | External team infra only; zero Go gateway daemon inside `srxd`. |

---

## Developer Workflow Analysis

1. **Deploy team gateway:** Platform teams launch Bifrost via Go binary, Docker, or Helm and define provider keys and tenant Virtual Keys in the web UI.
2. **Configure `MCP` allowlists:** Operators register upstream `STDIO`/`HTTP`/`SSE` `MCP` servers and restrict visible tools per Virtual Key.
3. **Connect Sharbh as client:** Add the Bifrost URL to Sharbh's user-global provider settings behind `AgentPolicyGate` and disable duplicate client-side retries.
4. **Stay native on solo laptops:** Single-user development bypasses Bifrost completely, running multi-key pinning, fallback ladders, and 5 SQLite circuit breakers directly inside Rust `srx-llm`.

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

## SWOT Analysis

* **Strengths:** Fast `Apache-2.0` Go gateway (`10,552` stars at `ent-v2.9.2-base`), unified LLM + `MCP` control plane, Virtual Key budgets, and freedom from Python proxy supply-chain pitfalls.
* **Weaknesses:** Extra local Go daemon and loopback hop for solo laptops, duplicate retry/breaker risk, zero awareness of `Cedar` taint labels, and mixed `ent-*` release tagging.
* **Opportunities:** Gives teams operating Bifrost a clean optional `Interop` endpoint for shared budget governance and centralized `MCP` filtering.
* **Threats:** Stale semantic caches serve cross-revision code answers if keys omit repo hashes, and stacked proxy+client retries amplify outage traffic.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Leaked Virtual Keys allow unauthorized team quota consumption. | Seal Virtual Keys in OS keyrings behind host egress proxy. |
| Tampering | Stale semantic cache hits return wrong code completions silently. | Bind cache isolation externally or bypass cache on repo-sensitive calls. |
| Repudiation | External HTTP gateway logs miss local Task DAG and taint context. | Record every outbound call and receipt inside `srx-audit.db`. |
| Information Disclosure | Shared semantic cache risks leaking prompts across tenants. | Require strict tenant/context hashing or disable semantic caching. |
| Denial of Service | Stacked client + Bifrost retries amplify `429`/`5xx` storms. | Disable duplicate `srx-llm` retry amplification when targeting Bifrost. |
| Elevation of Privilege | Untrusted repo config overrides `OPENAI_BASE_URL` to attacker host. | Allow gateway URL overrides strictly from user-global `.srx/` config. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Bifrost (`ent-v2.9.2-base`) | Python Proxies (`LiteLLM`) | Sharbh Native (`srx-llm` + `Interop`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` core (enterprise tags) | Mixed OSS / enterprise tiers | Core `MIT` (zero Go proxy locally) |
| Runtime stack | Go binary (`sync.RWMutex`) | Python runtime + GIL limits | Pure-Rust `reqwest` + `rustls` |
| Solo laptop footprint | Separate Go daemon + web UI | Heavy Python container | In-process `<50 MB` idle `srxd` |
| `MCP` tool governance | Built-in per-key allowlists | Limited / plugin-based | Native `Cedar` + `TrustRank` + `MCP` |
| Air-gap / offline mode | Routes local `Ollama` via proxy | Routes local models via proxy | Direct local `srx-llm` offline default |
| Operating cost / TCO | Extra K8s/daemon ops for teams | Python dep & memory cost | Zero sidecar for solo developers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / FinOps engineer:** Needs Virtual Key budgets, `35+` provider failover, and centralized `MCP` allowlists across multiple teams.
* **Solo developer:** Needs fast direct retries and 5 local SQLite spend breakers without operating a separate Go proxy daemon.
* **Security architect:** Needs edition-verified `Apache-2.0` builds and strict `Cedar` taint tracking beyond plain HTTP proxy rules.
* **Switching friction and migration:** Redirecting `OPENAI_BASE_URL` in user-global config lets teams integrate Bifrost with zero app code rewrites.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Duplicate retry storm | Client and Bifrost both retry `429`/`5xx` | API quota spike and slow errors | High | Disable `srx-llm` client retries when routing through Bifrost. |
| Cross-revision cache hit | Semantic cache omits repo/commit hash | Stale or wrong code returned | High | Disable semantic caching on mutating code-edit workflows. |
| Edition license mismatch | Installing enterprise-tagged plugin unaware | Compliance risk on `Apache-2.0` team | Medium | Audit `ent-*` plugin license scope before team deployment. |
| Repo base-URL hijack | Untrusted repo overrides gateway env var | Prompts exfiltrated to rogue endpoint | Critical | Restrict base-URL overrides strictly to user-global `.srx/` config. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering, FinOps, and AI infrastructure teams managing `35+` LLM providers, team Virtual Key budgets, and centralized `MCP` tool governance across multi-user orgs. |
| **Positioning & Messaging** | High-throughput `Apache-2.0` Go LLM and `MCP` gateway delivering sub-millisecond overhead (upstream claims `~11 us` microbenchmark), adaptive `429`/`5xx` failover, and zero Python GIL bottlenecks. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`maximhq/bifrost`, `10,576` stars, `ent-v2.9.2-base`), Go binary, `npx`, Docker Hub, Kubernetes Helm charts, and drop-in `OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` swaps. |
| **Pricing, Packaging & Monetization** | Open-core model: `Apache-2.0` core gateway (`github.com/maximhq/bifrost/core`) paired with enterprise-tagged plugins (`ent-v2.9.2-base`), SSO, and Maxim observability (`Undisclosed` commercial pricing). |
| **Sales Motion & Adoption Loop** | Developers swap Python proxies like `LiteLLM` for Bifrost's single Go binary via `OPENAI_BASE_URL`, then expand into team Virtual Keys, Complexity Router, semantic caching, and enterprise SSO. |
| **Ecosystem, Partnerships & Moats** | Unified LLM + `MCP` (`STDIO`/`HTTP`/`SSE`) control plane, `35+` provider adapters, OpenTelemetry exports (`Prometheus`, `Grafana`, `Maxim`), and embeddable Go SDK. |
| **Retention, Expansion & Risks** | Solo-laptop daemon overhead, duplicate retry amplification when stacked behind smart clients, stale semantic caches omitting repo hashes, and mixed `ent-*` plugin license ambiguity. |

### Sharbh Counter-GTM Playbook

* Support organizational Bifrost gateways as an optional user-global `Interop` provider URL behind `AgentPolicyGate`. Keep Go gateway binaries outside `<50 MB` `srxd` (`ADR-0006`, `ADR-0011`).
* Give solo developers a zero-sidecar path directly through pure-Rust `srx-llm` (multi-key pinning, fallback ladders, and 5 SQLite circuit breakers). Disable duplicate client retries when targeting Bifrost (`specs/kernel.md`).
* Keep Sharbh's boundary clear. Team FinOps gateways remain optional external infrastructure, while local `Cedar` + `TrustRank` policies govern workspace taint and `MCP` safety.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
