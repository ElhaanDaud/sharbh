# OpenRouter

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [OpenRouter](https://openrouter.ai)
* **Access & License:** **Proprietary** commercial SaaS *(credit-purchase fee ~5.5–8%; BYOK supported; underlying models carry separate upstream licenses)*
* **Language / Stack:** Hosted OpenAI-compatible HTTP API (`/chat/completions`, `/completions`, `/responses`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenRouter**

---

## Core Concepts & Technical Mechanisms

OpenRouter operates a hosted single-endpoint API aggregator spanning proprietary and open-weight LLM providers.

* **Unified wire surface:** Exposes OpenAI-compatible endpoints (`/chat/completions`, `/completions`, `/responses`) with dynamic Auto Routers and cross-provider fallback chains.
* **Data-retention controls:** Defaults to zero-data-retention routing unless the caller opts into logging discounts, and supports bring-your-own-key (BYOK) passthrough.
* **Commercial model:** Charges a SaaS credit-purchase markup (~5.5–8%) governed by commercial Terms of Service and Enterprise Access Agreements.

---

## Architectural Trade-offs & Limitations

* **Mandatory cloud egress:** Cannot run air-gapped, offline, or inside strict sovereign environments.
* **Closed routing logic:** Auto Router heuristics, uptime routing, and server-side fallback decisions are proprietary and cannot be audited or reproduced locally.
* **Intermediary trust surface:** Even with default zero-data-retention, requests traverse a third-party multi-tenant SaaS proxy before reaching upstream model providers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Single API key and URL surface giving rapid access to many upstream commercial and open-weight models without integrating dozens of vendor billing accounts.
* Server-side fallbacks reduce caller-side boilerplate during upstream provider outages.

### How Sharbh Outperforms or Uses It
* **Optional user-configured `Interop` only:** Users who explicitly want cloud aggregation can configure OpenRouter as an external OpenAI-compatible URL exclusively inside user-global trust-root config (never from untrusted repository configs).
* **Native Rust routing and local inference:** Inside `srx-llm`, Sharbh performs provider routing, retries, fallbacks, and local model serving (`mistral.rs`) directly in Rust with transparent cost circuit breakers driven by `models.dev` — no SaaS intermediary fee required.
* **Credential isolation:** OpenRouter keys are injected solely by Sharbh's host credential-injecting egress proxy and never placed into child worker environments.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never treats a proprietary cloud aggregator as a default or required runtime dependency.
* Never allows repository-level configuration files to redirect egress or credentials toward an arbitrary third-party aggregator URL.
* Keeps solo offline workflows operational via local `mistral.rs` models when internet egress is disabled.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
