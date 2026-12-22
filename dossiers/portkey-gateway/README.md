# Portkey Gateway

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Portkey-AI/gateway](https://github.com/Portkey-AI/gateway)
* **Access & License:** Open-source core, **MIT** *(commercial cloud control plane adds SSO, SOC 2 / ISO 27001 / HIPAA compliance, and isolated audit storage)*
* **Language / Stack:** TypeScript (`Node.js`, `Bun`, `Cloudflare Workers`, Docker, Kubernetes/Helm; ~100–120 KB build) with `/plugins` guardrail middleware
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Portkey Gateway** (`Portkey-AI/gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Portkey-AI/gateway` | SPDX `MIT` | release `v1.15.2` | stars `13,536` | pushed `2026-11-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.15.2`, pushed `2026-11-20`):** Upstream maintains `13,533` GitHub stars under `MIT` (Gateway 2.0 merged core routing into open source; SSO/SOC 2/HIPAA stay commercial).
* **Broad provider surface:** Translates unified OpenAI-compatible requests across `250+` providers and `1,600+` model endpoints including local servers.
* **Declarative resilience:** Moves conditional routing, weighted load balancing, automatic `429`/`5xx` fallbacks, backoff retries, and exact/semantic caching into JSON `Configs`.
* **Synchronous guardrail plugins:** Ships `50+` `/plugins` checks (`beforeRequestHook`, `afterRequestHook`) for PII, injection, regex, JSON schema, and webhook `BYOG` checks.
* **Multi-target edge bundle:** Builds ~100–120 KB TypeScript output targeting `Node.js`, `Bun`, `Cloudflare Workers`, Docker, and Kubernetes/Helm.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `x-portkey-config` | HTTP header | Passes routing, fallback, and guardrail JSON per request. | Allowlisted server-side only; never trust untrusted workspace headers. |
| `x-portkey-provider` / `virtual-key` | HTTP headers | Selects target upstream provider and managed credential alias. | Set inside user-global config behind host egress proxy. |
| `/plugins` hooks | Middleware | Runs synchronous `beforeRequestHook` and `afterRequestHook` guards. | External gateway feature; Sharbh runs native checks in `srx-llm`. |
| `npx @portkey-ai/gateway` | CLI / runtime | Starts local proxy on `Node.js`, `Bun`, Docker, or Workers. | Optional external HTTP endpoint only; zero JS runtime inside `srxd`. |
| `BYOG` webhooks | Guardrail | Calls external HTTP evaluator during request/response flow. | Kept off critical local path to avoid extra streaming round trips. |

---

## Developer Workflow Analysis

1. **Deploy gateway proxy:** Teams launch `Portkey-AI/gateway` on `Cloudflare Workers`, `Node.js`, `Bun`, Docker, or Kubernetes with declarative JSON configs.
2. **Attach guardrails and fallbacks:** Operators enable fallback chains (`429`/`5xx`), weighted key splits, caching, and synchronous `/plugins` checks.
3. **Connect OpenAI-compatible clients:** Point existing apps or Sharbh user-global config at the Portkey HTTP endpoint.
4. **Prevent double retries in Sharbh:** When targeting Portkey as `Interop`, Sharbh disables duplicate client retries so timeout and cost budgets stay single-authority; direct sessions run natively in Rust `srx-llm`.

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

## SWOT Analysis

* **Strengths:** Compact ~100–120 KB `MIT` TypeScript bundle (`13,533` stars at `v1.15.2`), `250+` provider adapters, edge `Workers` support, and `50+` synchronous guardrail plugins.
* **Weaknesses:** External JS runtime hop, competing retry/circuit-breaker state if stacked naively, caller-header override risk, webhook latency, and commercial enterprise split.
* **Opportunities:** Gives teams with existing Portkey edge deployments a drop-in OpenAI-compatible `Interop` target behind Sharbh's `Cedar` and egress policies.
* **Threats:** Untrusted `x-portkey-config` headers bypass intended routing/guardrails, and double retry loops amplify API spend during outages.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Weakly restricted virtual keys let unauthorized callers spend team quota. | Keep provider/virtual keys inside OS keyrings and host egress proxy. |
| Tampering | Caller-supplied `x-portkey-config` headers override routing or skip guards. | Pin routing policies server-side and enforce `AgentPolicyGate` allowlists. |
| Repudiation | OSS proxy lacks commercial enterprise isolated audit log storage. | Record provider calls, tokens, and circuit breakers in `srx-audit.db`. |
| Information Disclosure | Remote `BYOG` webhooks send raw prompt payloads to third-party endpoints. | Restrict outbound egress via explicit `(scheme, host, path_prefix)` rules. |
| Denial of Service | Stacked client + gateway retries amplify traffic spikes on `429`/`5xx`. | Disable conflicting `srx-llm` retry amplification when using Portkey. |
| Elevation of Privilege | Untrusted repo configs must not redirect calls to attacker proxy URLs. | Allow external gateway overrides strictly from user-global `.srx/` config. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Portkey Gateway (`v1.15.2`) | Managed Cloud LLM Gateways | Sharbh Native (`srx-llm` + `Interop`) |
| --- | --- | --- | --- |
| License | `MIT` core (cloud tier commercial) | Proprietary SaaS | Core `MIT` (zero JS runtime hop) |
| Runtime stack | `Node.js` / `Bun` / `CF Workers` | Closed cloud infra | Pure-Rust `reqwest` + `rustls` |
| Bundle / idle footprint | ~100–120 KB JS + runtime process | Cloud-only | In-process `<50 MB` idle `srxd` |
| Provider coverage | `250+` adapters, `1,600+` models | Vendor-curated catalog | Direct APIs + local + optional Portkey |
| Air-gap / offline mode | Requires local JS runtime + weights | No offline mode | Native offline `srx-llm` default |
| Operating cost / TCO | Extra proxy hop + cloud SSO tier | Per-request gateway pricing | Zero proxy hop for direct/local calls |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge / JS platform team:** Needs declarative multi-provider fallbacks and guardrails running inside `Cloudflare Workers` or Kubernetes.
* **Enterprise governance lead:** Needs centralized virtual keys, EU residency routing, and compliance reporting across multiple apps.
* **Local-first developer:** Needs low-latency retries, fallbacks, and 5 SQLite spend breakers with zero extra JS sidecar daemon.
* **Switching friction and migration:** Connecting existing Portkey URLs in user-global config lets teams adopt Sharbh immediately with zero gateway teardown.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Retry storm amplification | Both `srx-llm` and Portkey retry `429`/`5xx` | Quota drain and latency spikes | High | Keep one retry authority; disable client retries behind gateway. |
| Header policy bypass | Untrusted request sets `x-portkey-config` | Requests skip guards or change region | Critical | Enforce server-side configs and user-global `.srx/` allowlists. |
| Critical-path webhook stall | Synchronous `BYOG` evaluator times out | Token streaming pauses or fails | Medium | Keep external webhooks off local default `srx-llm` path. |
| Untrusted repo redirect | Repo config rewrites gateway base URL | Prompt and code exfiltration | Critical | Block untrusted repo configs from weakening egress policy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge/JS platform teams on `Cloudflare Workers` or Kubernetes and enterprise AI governance leads who manage multi-provider keys and EU residency rules. |
| **Positioning & Messaging** | Compact ~100–120 KB `MIT` AI gateway (`v1.15.2`) that moves `250+` provider adapters, fallback chains, caching, and `50+` guardrails into JSON `Configs`. |
| **Distribution & Acquisition Channels** | `Portkey-AI/gateway` GitHub repo (`13,536` stars), `npx @portkey-ai/gateway`, Docker images, Kubernetes Helm charts, and `portkey.ai` cloud docs. |
| **Pricing, Packaging & Monetization** | Open-core model: `$0` `MIT` OSS gateway feeds commercial Portkey Cloud with SSO, SOC 2, ISO 27001, HIPAA, and audit stores (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Product-led OpenAI-SDK base-URL swap and `x-portkey-config` headers onboard developers fast; compliance and isolated audit logs convert teams to Cloud tiers. |
| **Ecosystem, Partnerships & Moats** | First-class `Cloudflare Workers`, `Node.js`, `Bun`, and Helm targets plus `BYOG` outbound webhooks create broad edge-proxy stickiness. |
| **Retention, Expansion & Risks** | Header-config override hazards, `BYOG` webhook latency, and commercial enterprise feature splits push local-first teams toward embedded routing. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Connect existing Portkey Cloud or edge deployments as optional OpenAI-compatible HTTP endpoints in user-global `.srx/` config behind `AgentPolicyGate`, `Cedar`, and egress rules (`ADR-0006`, `ADR-0011`).
* **Zero-lock-in path:** Route local and direct-API sessions natively through pure-Rust `srx-llm` (`reqwest` + `rustls`) with `5` SQLite spend breakers and single-authority retry budgets.
* **Boundary messaging:** Keep Node.js, Bun, and Cloudflare Workers runtimes out of Sharbh's `MIT` daemon so teams avoid duplicate JS sidecars and cloud lock-in.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
