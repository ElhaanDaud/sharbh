# OpenRouter

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [OpenRouter](https://openrouter.ai) | [OpenRouter Docs](https://openrouter.ai/docs)
* **Access & License:** **Proprietary** commercial SaaS API aggregator (existing baseline notes `~5.5-8%` credit-purchase fee; BYOK supported; underlying models carry separate upstream licenses)
* **Language / Stack:** Hosted multi-tenant OpenAI-compatible HTTP gateway (`https://openrouter.ai/api/v1`) serving `/chat/completions`, `/completions`, and `/responses`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenRouter**
<!-- srx:research:start -->
* **Verified Snapshot:** source `openrouter.ai` (two-layer model/provider routing + BYOK) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Accessed via OpenAI-compatible CLIs, SDKs, and agents pointing at `openrouter.ai/api/v1`. |
| **TUI** | None | No first-party terminal client ships. |
| **Desktop GUI** | None | API service only; third-party UIs and LM Studio plugins connect remotely. |
| **IDE** | Indirect | Widely supported via BYOK OpenAI-compatible base URLs across IDEs and extensions. |
| **Web** | Full | Cloud portal offers chat playground, key management, spend caps, privacy filters, and model rankings. |
| **Mobile** | None | Web-only console access. |
| **Tablet** | None | Web-only console access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Two-layer routing:** Layer 1 (**Model Routing**) picks fallback models on downtime or context mismatch; Layer 2 (**Provider Routing**) selects underlying host pools dynamically by price, latency, uptime, or throughput.
* **Free testing tier tags:** Model IDs suffixed with `:free` allow zero-cost smoke tests subject to rate limits.
* **Granular token billing:** Bills independently per million prompt and completion tokens across fluctuating backend providers unless caller constraints pin exact hosts.
* **Data-retention controls:** Defaults to zero-data-retention routing unless callers opt into logging discounts; supports BYOK upstream provider credentials.

---

## Core Concepts and Technical Mechanisms

* **Unified single-endpoint catalog:** Abstracts dozens of proprietary and open-weight model APIs behind one OpenAI-compatible base URL and API key.
* **Dynamic cross-provider failover:** Shifts traffic transparently across alternate hosts when one inference provider hits rate limits or outages.
* **Preference-constrained routing:** Lets callers filter or sort providers by latency, throughput, price ceiling, or zero-data-retention compliance.
* **Spend accounting and key limits:** Issues scoped sub-keys with hard credit budgets for CI jobs and experimental agents.

```mermaid
flowchart LR
    Client["srx-llm (User-Global Config Only)"] --> Proxy["srx-sandbox Host Egress Proxy"]
    Proxy --> Gw["OpenRouter API (openrouter.ai/api/v1)"]
    Gw --> L1["Model Routing (Fallback Chain)"]
    L1 --> L2["Provider Routing (Price / Latency / ZDR)"]
    L2 --> Hosts["Upstream Model Providers"]
```

---

## Empirical Metrics and Benchmarks

* **Credit markup vs. direct APIs:** Adds a `~5.5-8%` platform fee on credit purchases (`openrouter.ai/pricing` defines current exact schedules); BYOK lowers intermediary billing markup.
* **Proxy hop latency:** Extra network hop through OpenRouter servers adds measurable TTFB overhead compared to direct regional endpoints or local `mistral.rs` (`Unmeasured` inside Sharbh CI).
* **Cache hit rate across dynamic providers:** Automatic switching across backend hosts can miss provider-local prompt KV-caches unless callers pin one provider (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Third-party multi-tenant intermediary:** Even under default zero-data-retention policies, prompts and source context traverse OpenRouter servers before reaching upstream hosts.
* **Closed routing heuristics:** Auto Router selection, uptime weighting, and fallback ordering remain proprietary and unauditable.
* **Repo-config redirect hazard:** Untrusted repository config files that override `base_url` could exfiltrate prompts and keys to rogue proxy endpoints if not blocked at the user trust root.
* **Mandatory cloud egress:** Cannot function offline or inside `Airgap-Local` repositories.
* **KV-cache fragmentation:** Unpinned dynamic provider switching reduces prompt-cache hit ratios and raises effective token costs.

---

## Architectural Trade-offs and Limitations

* **SaaS fee overhead:** Pays ongoing intermediary margin for routing logic that pure Rust executes locally.
* **No local inference path:** Pure cloud aggregator without embedded GPU/CPU weight execution.
* **Limited deterministic auditing:** Caller-side logs cannot independently inspect internal server-side fallback decisions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* One API key and OpenAI-compatible URL unlock broad multi-vendor model access with instant fallbacks.
* Useful for rapid model evaluation and optional `:free` tier smoke checks without maintaining dozens of billing accounts.

### How Sharbh Outperforms or Uses It

* **Optional user-global `Interop` only:** Configured exclusively inside the user-global trust root — untrusted repo configs can never redirect `srx-llm` traffic to OpenRouter or any arbitrary endpoint (`ADR-0004`, `ADR-0006`, `FF-LLM-001`).
* **First-party Rust routing (`srx-llm`):** Implements multi-provider routing, retries, sticky prompt-cache pinning, `models.dev` cost circuit breakers, and local `mistral.rs` spillback directly with zero intermediary markup (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **Host-isolated credential injection:** Injects OpenRouter keys solely inside the `srx-sandbox` egress proxy; zero bearer tokens reach child agent processes (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a proprietary SaaS API aggregator as a default runtime dependency.
* Never let repository-level config files override provider base URLs or redirect credentials.
* Never break offline local workflows when internet egress is disabled.

---

## Primary Sources

* [OpenRouter Official Site](https://openrouter.ai)
* [OpenRouter Provider Routing Docs](https://openrouter.ai/docs/features/provider-routing)
* [OpenRouter Pricing & Credits](https://openrouter.ai/pricing)
* [LM Studio OpenAI-Compat Integration](https://lmstudio.ai/docs/developer/core/server)

---

## Cross-References

* [LM Studio Dossier](../lm-studio/README.md)
* [OpenCode Auth Plugins Dossier](../opencode-auth-plugins/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
