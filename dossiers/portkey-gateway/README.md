# Portkey Gateway

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Portkey-AI/gateway](https://github.com/Portkey-AI/gateway)
* **Access & License:** Open-source core, **MIT** *(commercial cloud control plane adds SSO, SOC 2 / ISO 27001 / HIPAA compliance, and isolated audit storage)*
* **Language / Stack:** TypeScript (`Node.js`, `Bun`, `Cloudflare Workers`, Docker, Kubernetes/Helm; ~100–120 KB build) with `/plugins` guardrail middleware
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Portkey Gateway** (`Portkey-AI/gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Portkey-AI/gateway` | SPDX `MIT` | release `v1.15.2` | stars `13,533` | pushed `2026-11-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Portkey Gateway (`v1.15.2`) is a compact `MIT`-licensed OpenAI-compatible AI gateway that moves multi-provider routing, resilience, and synchronous guardrails out of application code into declarative JSON `Configs`.

* **250+ provider adapter layer:** Translates unified OpenAI-compatible requests across 250+ providers and 1,600+ model endpoints (`OpenAI`, `Anthropic`, `Gemini`, `Mistral`, `Bedrock`, `Vertex`, and local servers).
* **Conditional routing configs:** Routes traffic dynamically by runtime metadata, user tier, geography (such as EU residency), request path, or parameters like `temperature`.
* **Automatic fallback chains:** Shifts traffic automatically to secondary providers or models on `429` rate limits or `5xx` upstream outages.
* **Weighted load balancing:** Splits traffic proportionally across multiple keys, deployments, or regions for quota smoothing.
* **Exponential backoff retries:** Handles transient upstream errors declaratively inside gateway config without rewriting client SDK logic.
* **Semantic and exact caching:** Caches completions at the gateway edge to trim repeated prompt latency and spend.
* **50+ synchronous guardrails (`/plugins`):** Inspects requests and responses inline for prompt injection, PII, gibberish, regex patterns, JSON schema validity, and code-block formatting.
* **Orchestration actions:** Blocks, logs, retries, or falls back to a safer prompt/model when a guardrail hook fails.
* **Bring Your Own Guardrails (`BYOG`):** Invokes custom safety checks or third-party evaluators through outbound webhooks.
* **Multi-target JS bundle:** Ships as a small ~100–120 KB TypeScript bundle deployable on `Node.js`, `Bun`, `Cloudflare Workers`, Docker, or Kubernetes/Helm.
* **Open-core boundary:** Gateway 2.0 merged core routing into `Portkey-AI/gateway` (`MIT`), while enterprise SSO, isolated log storage, and compliance certifications remain commercial tiers.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Launched via `npx @portkey-ai/gateway`, Bun, Docker, or Helm charts. |
| TUI | None | Logs structured JSON HTTP access/trace records; no terminal UI dashboard. |
| Desktop GUI | None | No native desktop application. |
| IDE | None | Connects indirectly through OpenAI-compatible SDK base URLs. |
| Web | Partial | Core OSS includes a lightweight local console; full enterprise observability lives in Portkey Cloud. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Declarative header config:** Clients pass routing/fallback/guardrail policies inline via `x-portkey-config`, `x-portkey-provider`, and `x-portkey-virtual-key` headers or server-loaded config files.
* **Edge deployment targets:** First-class `Cloudflare Workers` adapters allow running low-cold-start routing outside traditional VM containers.
* **Plugin authoring:** Custom TypeScript guardrail plugins register under `/plugins` and execute synchronously on `beforeRequestHook` and `afterRequestHook`.
* **Docker/Helm packaging:** Standard container images and Helm charts simplify Kubernetes sidecar or ingress deployment.

---

## Architecture

```mermaid
flowchart LR
  App["Client / Sharbh srx-llm"] --> Pre["Guardrails (/plugins beforeRequestHook)"]
  Pre --> Router["Config Router (Conditional / Weighted / Fallback)"]
  Router --> Cache["Exact / Semantic Cache"]
  Cache --> LLM["250+ LLM Providers"]
  LLM --> Post["Guardrails (afterRequestHook / JSON / PII)"]
  Post --> App
```

* Moving routing configs and synchronous guardrail hooks into a small TypeScript proxy gives JS/edge teams uniform resilience across heterogeneous providers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `13,533` GitHub stars, release `v1.15.2`, pushed `2026-11-20`, license `MIT`.
* **Bundle and latency claims:** Upstream documents a ~100–120 KB build footprint and sub-1 ms proxy overhead; Sharbh has not independently benchmarked Portkey locally.
* **Local runtime cost:** Running Node.js, Bun, or Workers locally still adds an extra process, port, and loopback hop compared to in-process Rust routing.

---

## Architectural Trade-offs, Security & User Pain Points

* **External JS runtime hop:** Introduces Node.js, Bun, or Workers supervision and serialization overhead outside Sharbh's pure-Rust daemon.
* **Duplicate resilience state:** Stacking Portkey next to `srx-llm` creates competing retry budgets, cooldown timers, and circuit breakers unless client retries are disabled explicitly.
* **Header-driven config risk:** Accepting caller-supplied `x-portkey-config` headers without strict allowlists can let untrusted callers override intended model routing or skip guardrails.
* **Webhook guardrail latency:** Synchronous `BYOG` webhooks add network round trips and failure modes on the critical token-streaming path.
* **Commercial control-plane split:** Enterprise SSO, compliance certifications, and isolated audit stores sit outside the `MIT` repo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `MIT` reference architecture for weighted routing, fallback chains, circuit breaking, and composable synchronous guardrail hooks.
* Strong fit for teams deploying edge LLM proxies on `Cloudflare Workers`, Bun, Node.js, or Kubernetes.
* Lightweight bundle size minimizes container and Worker cold starts.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Existing Portkey deployments connect as OpenAI-compatible HTTP endpoints in Sharbh's user-global config behind `AgentPolicyGate`, `Cedar` policies, and the host egress proxy.
* **Native pure-Rust routing in `srx-llm`:** Local and direct-API sessions execute retries, backoff, weighted fallbacks, and 5 SQLite cost circuit breakers natively in Rust over `reqwest` + `rustls` with zero JS runtime hop.
* **Single retry authority:** Disables conflicting client-side retry amplification whenever routing through an external gateway so timeout and cost budgets stay deterministic.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Node.js, Bun, or Cloudflare Workers runtime bundled inside Sharbh's core binary.
* No invisible split of retry or circuit-breaker authority across proxy and client layers.
* No mandatory dependence on commercial cloud control planes for local routing or policy checks.

---

## Primary Sources

* [Portkey-AI/gateway GitHub repository](https://github.com/Portkey-AI/gateway)
* [Portkey official gateway documentation](https://portkey.ai/docs/product/ai-gateway)
* [Portkey-AI/gateway releases (v1.15.2)](https://github.com/Portkey-AI/gateway/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
