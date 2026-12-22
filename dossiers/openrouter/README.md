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
| **CLI** | Indirect | Called via OpenAI-compat CLIs, SDKs, and agents pointed at `openrouter.ai/api/v1`. |
| **TUI** | None | No first-party terminal client ships. |
| **Desktop GUI** | None | API service only; third-party UIs and `LM Studio` plugins connect remotely. |
| **IDE** | Indirect | Broad support via BYOK OpenAI-compat base URLs across IDEs and extensions. |
| **Web** | Full | Cloud portal offers playground, key management, spend caps, privacy filters, and rankings. |
| **Mobile** | None | Web-only console access. |
| **Tablet** | None | Web-only console access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Two-layer routing:** Layer 1 (`Model Routing`) picks fallback models on downtime; Layer 2 (`Provider Routing`) sorts hosts by price, latency, uptime, or throughput.
* **Free testing tier tags:** Model IDs ending in `:free` allow zero-cost smoke tests under rate limits.
* **Granular token billing:** Bills per million prompt and completion tokens across fluctuating backend hosts unless callers pin providers.
* **Data-retention controls:** Defaults to zero-data-retention (`ZDR`) routing unless callers opt into discounts; supports BYOK upstream keys.

---

## Core Concepts and Technical Mechanisms

`OpenRouter` (`Proprietary` SaaS, `https://openrouter.ai/api/v1`) aggregates multi-vendor LLMs behind one OpenAI-compatible gateway with two-layer model/provider routing, spend caps, and BYOK support.

* **Single-endpoint catalog:** Exposes `/chat/completions`, `/completions`, and `/responses` across proprietary and open-weight `LLM` models.
* **Model Routing (Layer 1):** Fails over across ordered fallback models when primary endpoints hit downtime or `context` caps.
* **Provider Routing (Layer 2):** Picks backend hosts dynamically by `price`, `latency`, `uptime`, or `throughput`.
* **Zero-data-retention (`ZDR`) filter:** Restricts routing to upstream hosts honoring zero-retention policies by default.
* **Free smoke-test tags (`:free`):** Marks rate-limited free endpoints for low-risk testing without credit burn.
* **`BYOK` upstream keys:** Lets callers bring direct vendor credentials to lower intermediary billing markup.
* **Scoped sub-keys:** Issues per-job `API` keys with hard credit ceilings for `CI` pipelines and experiments.
* **Credit fee markup:** Charges `~5.5-8%` platform fee on credit purchases (`openrouter.ai/pricing` holds live schedules).
* **Prompt `KV`-cache drift:** Unpinned host switches miss provider-local `KV` caches and raise effective token cost.
* **Third-party intermediary hop:** Routes prompts and source code through multi-tenant cloud `HTTP` servers before upstream hosts.

```mermaid
flowchart LR
    Client["srx-llm (User-Global Config Only)"] --> Proxy["srx-sandbox Host Egress Proxy"]
    Proxy --> Gw["OpenRouter API (openrouter.ai/api/v1)"]
    Gw --> L1["Model Routing (Fallback Chain)"]
    L1 --> L2["Provider Routing (Price / Latency / ZDR)"]
    L2 --> Hosts["Upstream Model Providers"]
```

---

## Release Notes and Feature Evolution

* **Two-layer routing + `/responses` parity:** Expanded beyond `/chat/completions` with configurable `ZDR`, price, and latency sorting.
* **BYOK + scoped sub-keys:** Added bring-your-own upstream keys and capped keys for safer agent automation.
* **Sharbh intake status (verified `2026-12-20`):** Optional user-global **`Interop`** gateway only; native routing runs inside `srx-llm`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Field | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `openrouter.ai/api/v1` | User global | Base URL in user trust root | Blocked in untrusted repos |
| `ZDR` provider filter | Routing | Excludes logging hosts | Enforced when enabled |
| `:free` model suffix | Model ID | Rate-limited smoke test tier | Optional CI eval only |
| Scoped sub-key cap | Secret | Hard credit ceiling per key | Sealed in host egress proxy |
| Sticky provider pin | Routing | Preserves prompt `KV` cache | Implemented in `srx-llm` |

---

## Developer Workflow Analysis

1. **Configure user-global only:** Developer enables `OpenRouter` inside the user trust root—never inside untrusted repo configs.
2. **Seal key in host proxy:** `srx-sandbox` egress proxy injects the bearer key so child agents never see raw tokens.
3. **Pin provider when caching:** Sticky host routing cuts token cost by preserving provider-local `KV` caches.
4. **Track spend with `srx-llm`:** First-party cost circuit breakers cap runaway agent loops locally.
5. **Spill back offline:** `AirgapLocal` repos route directly to local `mistral.rs` with zero intermediary fees.

---

## Empirical Metrics and Benchmarks

* **Credit markup vs. direct APIs:** Adds `~5.5-8%` fee on credit purchases (`openrouter.ai/pricing` holds live tables); BYOK trims markup.
* **Proxy hop latency:** Extra relay hop adds TTFB overhead versus direct regional APIs or local `mistral.rs` (`Unmeasured` inside Sharbh CI).
* **KV-cache hit rate:** Switching backend providers dynamically misses local prompt caches unless pinned (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Third-party intermediary:** Even under default `ZDR`, prompts and source code traverse `OpenRouter` servers before upstream hosts.
* **Closed routing heuristics:** Auto-router weights, uptime scores, and fallback order stay proprietary and unauditable.
* **Repo-config redirect hazard:** Untrusted repo configs overriding `base_url` can steal prompts and keys unless blocked at the user trust root.
* **Mandatory cloud egress:** Fails completely offline or inside `AirgapLocal` repositories.
* **`KV`-cache fragmentation:** Unpinned provider hops drop prompt-cache hit rates and raise token bills.
* **CVEs and advisories:** Proprietary cloud SaaS; no public NVD CVE identifier applies directly as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | One OpenAI-compat URL unlocks broad model catalogs; two-layer failover; `ZDR` filters; BYOK; scoped credit caps. |
| **Weaknesses** | `~5.5-8%` credit markup; closed routing heuristics; extra network hop; `KV`-cache misses; `0%` offline support. |
| **Opportunities** | Optional user-global multi-model gateway for smoke checks while `srx-llm` owns direct zero-markup routing (`FF-LLM-001`). |
| **Threats** | Untrusted repo configs redirecting `base_url` to rogue proxies to exfiltrate credentials and code. |

### Strategic Takeaways

* **SO:** Allow optional user-global `OpenRouter` attachment inside `srx-llm` for rapid model evaluation (`FF-LLM-001`).
* **WO:** Deliver native multi-provider routing, sticky `KV` pinning, `models.dev` cost breakers, and `mistral.rs` spillback in Rust (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **ST:** Refuse repo-level `base_url` overrides and inject `OpenRouter` keys only in the `srx-sandbox` egress proxy (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **WT:** Never require a SaaS API aggregator or break offline workflows when egress is off (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `OpenRouter` (`Proprietary` `Interop`) | Direct Provider APIs | `Sharbh srx-llm` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `~5.5-8%` fee + token cost | Direct token cost only | `MIT` core (`0%` markup) | Zero middleman |
| **Idle Footprint** | Cloud SaaS (zero local RAM) | Cloud SaaS | Native Rust facade | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Blocked (cloud-only) | Blocked (cloud-only) | Local `mistral.rs` spillback | Local-first |
| **Cache Efficiency** | Risk of unpinned misses | Direct sticky `KV` | Sticky pinning built in | Lowest token bill |
| **Sharbh Status** | Optional user-global `Interop` | Optional BYOK `Interop` | Built-in Rust router | User trust root |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Eval Engineer** | Compare many models quickly. | Managing dozens of API keys. | Zero; user-global URL. | Scoped `:free` smoke tests. |
| **Cost-Focused Team** | Cut recurring token overhead. | `5.5-8%` fee + cache misses. | Low; direct keys in `srx-llm`. | Zero-markup sticky routing. |
| **Security Engineer** | Stop `base_url` hijacking. | Repo configs swap endpoints. | Zero; user-global lock. | Host-sealed proxy keys. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo config swaps `base_url` endpoint. | User-global trust root lock. | Hard-reject repo-level URL overrides. |
| **Tampering** | Upstream host silently swaps model. | Provider pinning option. | Log returned model ID in receipt. |
| **Repudiation** | Disputed spend spike or host choice. | Portal usage logs. | Track token cost locally in `srx-llm`. |
| **Information Disclosure** | Prompts traverse non-`ZDR` host. | Default `ZDR` filter. | Block egress on `AirgapLocal` repos. |
| **Denial of Service** | Agent hits `:free` rate limit loop. | Model fallback chains. | Enforce local circuit breakers. |
| **Elevation of Privilege** | Child process reads API bearer key. | Scoped sub-key caps. | Inject keys inside host proxy only. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Repo config hijacks `base_url`** | Critical | Medium | Full prompt + key theft | Trust-root config check | Reject untrusted endpoint override. |
| **Unpinned provider drops `KV` cache** | Low | High | Higher token billing | Cost spike alert | Pin sticky provider per session. |
| **Intermediary outage halts agents** | High | Low | Lost cloud inference | HTTP `5xx` breaker | Fail over to direct API or `mistral.rs`. |
| **Non-`ZDR` host logs private code** | High | Low | Data retention breach | Routing header check | Require `ZDR` or keep repo local. |
| **Runaway agent drains credit cap** | Medium | High | Unexpected SaaS spend | `models.dev` breaker | Trip local token/dollar cap. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Evaluation engineers, multi-model builders, and teams wanting one OpenAI-compatible endpoint across proprietary and open-weight LLMs without juggling accounts. |
| **Positioning & Messaging** | Proprietary SaaS LLM router (`openrouter.ai/api/v1`) offering two-layer model/provider failover, default `ZDR` privacy filters, BYOK, and scoped credit caps. |
| **Distribution & Acquisition Channels** | Self-serve cloud portal (`openrouter.ai`), OpenAI-compat base URL integrations across CLIs/IDEs/`LM Studio`, and `:free` smoke-test model tags. |
| **Pricing, Packaging & Monetization** | Commercial SaaS charging `~5.5-8%` credit-purchase fee plus token spend (BYOK lowers markup); total ARR and customer counts remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Product-led signup lets developers test `:free` models immediately, fund credits or attach BYOK keys, and issue scoped sub-keys for CI. |
| **Ecosystem, Partnerships & Moats** | Broad catalog aggregation across `/chat/completions`, `/completions`, and `/responses` plus public model rankings create strong marketplace liquidity. |
| **Retention, Expansion & Risks** | `~5.5-8%` credit fee, closed routing heuristics, unpinned `KV`-cache misses (`Unmeasured`), `0%` offline `AirgapLocal` support, and repo `base_url` hijack risks push high-volume teams direct. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Allow `OpenRouter` strictly inside the user-global trust root as an optional `Interop` gateway (`FF-LLM-001`), blocking untrusted repo `base_url` overrides.
* **Zero-lock-in expansion path:** Inject scoped keys solely inside the `srx-sandbox` egress proxy while routing production traffic natively via `srx-llm` sticky `KV`-cache pinning, `models.dev` cost breakers, and `mistral.rs` local spillback (`ADR-0001`–`ADR-0008`).
* **Boundary messaging:** Teams use `:free` or BYOK `OpenRouter` catalogs for quick cloud evaluations without paying `~5.5-8%` intermediary fees or losing offline `AirgapLocal` builds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* One `API` key and OpenAI-compatible URL unlock broad multi-vendor model access with instant fallbacks.
* Useful for fast model comparisons and optional `:free` tier smoke checks without dozens of billing accounts.

### How Sharbh Outperforms or Uses It

* **Optional user-global `Interop` only:** Configured exclusively inside the user-global trust root—untrusted repo configs can never redirect `srx-llm` traffic to `OpenRouter` or any arbitrary URL (`ADR-0004`, `ADR-0006`, `FF-LLM-001`).
* **First-party Rust routing (`srx-llm`):** Implements multi-provider routing, retries, sticky prompt-cache pinning, `models.dev` cost circuit breakers, and local `mistral.rs` spillback directly with zero intermediary markup (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **Host-isolated credential injection:** Injects `OpenRouter` keys solely inside the `srx-sandbox` egress proxy; zero bearer tokens reach child agent processes (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a proprietary SaaS `API` aggregator as a default runtime dependency.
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
