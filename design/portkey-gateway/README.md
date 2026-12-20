# Portkey Gateway

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Portkey-AI/gateway](https://github.com/Portkey-AI/gateway)
* **Access & License:** **MIT** core *(Gateway 2.0 merged core gateway capabilities into `Portkey-AI/gateway`; managed cloud control plane, SOC 2/ISO 27001/HIPAA compliance, SSO, and isolated storage remain commercial tiers)*
* **Language / Stack:** TypeScript (Node.js, Bun, Cloudflare Workers, Docker, or Kubernetes/Helm; ~100–120 KB build footprint) with extensible `/plugins` middleware pipeline
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Portkey Gateway** (`Portkey-AI/gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Portkey-AI/gateway` | SPDX `MIT` | release `v1.15.2` | stars `13,533` | pushed `2026-11-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Portkey Gateway is a compact `MIT`-licensed OpenAI-compatible HTTP proxy emphasizing traffic resilience and pluggable request/response middleware.

* **Resilience primitives:** Implements retries with exponential backoff, cross-provider fallbacks, weighted load balancing, circuit breaking, and semantic caching across 1,600+ model endpoints.
* **Extensible plugin pipeline:** Runs input and output guardrail plugins inside `/plugins` before forwarding requests or returning completions.
* **Multi-target JS deployment:** Packages into a ~100–120 KB TypeScript bundle deployable on Node.js, Bun, Cloudflare Workers, Docker, or Kubernetes/Helm.

---

## Architectural Trade-offs & Limitations

* **External JavaScript runtime:** Requires Node.js, Bun, or Workers out-of-process from Rust, adding an extra network hop, serialization layer, and runtime supervision surface for local use.
* **Duplicate routing state:** Running Portkey as a local sidecar alongside a Rust HTTP client duplicates retry budgets, timeouts, and circuit-breaker state across two layers unless one layer delegates completely.
* **Commercial control plane split:** Enterprise SSO, compliance certifications, and isolated audit storage remain outside the `MIT` repo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, small-footprint `MIT` reference design for LLM resilience primitives (weighted routing, fallbacks, circuit breaking, and composable guardrail hooks).
* Useful standalone gateway for organizations standardizing on Cloudflare Workers or Kubernetes sidecars in front of multiple hosted LLM providers.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Users operating an existing Portkey Gateway deployment can target it as a standard OpenAI-compatible HTTP endpoint configured in Sharbh's user-global trust root, gated behind `AgentPolicyGate`, `Cedar` policies, and the host egress proxy.
* **Native Rust routing inside `srx-llm`:** For local and direct-API workflows, Sharbh implements retries, backoff, weighted fallbacks, circuit breaking, and 5 SQLite cost circuit breakers directly in Rust inside `srx-llm` (candidate `LlmTransport` backends: `genai` or `opencode-ai` `packages/ai-rs/` over `reqwest` + `rustls`), eliminating the JS runtime hop entirely.
* **Single budget authority:** When targeting an external gateway, Sharbh disables conflicting client-side retry amplification so timeout and cost accounting remain deterministic.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Node.js, Bun, or Cloudflare Workers runtimes inside Sharbh's core binary or default local install.
* Never splits retry or circuit-breaker authority invisibly between a sidecar proxy and the worker client.
* Never depends on Portkey's commercial cloud control plane for local routing or policy enforcement.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
