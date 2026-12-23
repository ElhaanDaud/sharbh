# OpenCode Zen / Go

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [OpenCode](https://opencode.ai) | [OpenCode Zen / Console Docs](https://opencode.ai/docs/zen) | [OpenCode Go](https://opencode.ai/go)
* **Access & License:** **Proprietary** commercial SaaS model gateway and subscription tiers (separate from the `MIT` OpenCode CLI/ADE audited in [dossiers/opencode](../opencode/README.md))
* **Language / Stack:** Hosted multi-dialect API gateway (`https://opencode.ai/zen/v1` for pay-as-you-go Console credits; `https://opencode.ai/zen/go/v1` for flat-rate monthly open-weight plans)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenCode Zen / Go**
<!-- srx:research:start -->
* **Verified Snapshot:** source `opencode.ai` (Zen PAYG `/zen/v1` + Go monthly `/zen/go/v1`) | license `Proprietary` | verified `2026-12-23` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Accessed via OpenCode CLI or external OpenAI/Anthropic-compatible clients with an API key. |
| **TUI** | Indirect | Built into OpenCode `OpenTUI` sessions via OpenCode Console authentication. |
| **Desktop GUI** | Indirect | Built into `OpenCode Desktop` via Console credentials. |
| **IDE** | Indirect | Supported in third-party IDE tools via OpenAI-compatible base URLs. |
| **Web** | Full | OpenCode Console manages credits, API keys, Go subscriptions, and workspace billing. |
| **Mobile** | Indirect | Accessible through `OpenCode Mobile` linked to Console accounts. |
| **Tablet** | Indirect | Responsive web and companion app access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Multi-dialect endpoints:** Zen routes Anthropic models on `/zen/v1/messages`, OpenAI reasoning/Codex models on `/zen/v1/responses`, and other models on `/zen/v1/chat/completions`.
* **Subscription tier structure:** OpenCode Go separates fixed monthly open-weight plans (`~$10/mo` Go, `~$40/mo` Go Plus, `~$20/member/mo` Go Teams) with rolling usage caps.
* **Client `User-Agent` and ToS:** Third-party access to flat-rate Go plans depends on upstream terms of service. Sharbh sends an honest Sharbh `User-Agent` without spoofing.
* **Separate dossier boundary:** Per Verdict-Homogeneity ([sources.md](../sources.md)), Track 4 `Supersede` `opencode` stays in [dossiers/opencode/README.md](../opencode/README.md); this Track 9 `Interop` dossier tracks the hosted gateway separately.

---

## Core Concepts and Technical Mechanisms

OpenCode Console offers two hosted inference profiles under one provider ecosystem:

* **OpenCode Zen (Pay-As-You-Go Console Credits):** Curated model gateway providing on-demand access to frontier models (for example Claude, GPT, and Gemini families) plus select open-weight and free models under one API key.
* **OpenCode Go (Flat-Rate Monthly Subscription):** Fixed monthly plan targeting daily open-weight coding traffic (for example DeepSeek and Qwen families) with rolling usage limits rather than unbounded per-token billing.
* **Single-key billing consolidation:** Replaces separate vendor accounts with one Console credential billed per token (`Zen`) or monthly (`Go`).
* **Rolling-window limits:** When a Go subscription hits a rolling window cap, requests return rate-limit responses until the window resets rather than deleting account validity.
* **Zero local inference:** Both services operate strictly as cloud HTTPS endpoints and fail offline.

```mermaid
flowchart LR
    Srx["srx-llm (UserGlobal Config Only)"] --> Proxy["srx-proxy (Keyring + Honest User-Agent)"]
    Proxy -->|"Metered PAYG"| Zen["opencode.ai/zen/v1 (/messages, /responses, /chat/completions)"]
    Proxy -->|"QuotaPack (BYO ToS)"| Go["opencode.ai/zen/go/v1 (Rolling Window Caps)"]
    Go -->|"QuotaWindowExhausted"| Backoff["QuotaDepleted (status=cooldown, reason=quota_*)"]
    Backoff -->|"allow_paid_spillover = false"| Local["LocalFree Fallback (No Silent Paid Overage)"]
```

---

## Release Notes and Feature Evolution

* **2025–2026 Zen-to-Console consolidation:** Integrated legacy OpenCode Zen pay-as-you-go credits into the OpenCode Console while preserving `/zen/v1` API access and free model tiers.
* **OpenCode Go tier expansion:** Added Go (`~$10/mo`), Go Plus (`~$40/mo`), and Go Teams (`~$20/member/mo`) flat-rate open-weight subscriptions.
* **Sharbh intake status (verified `2026-12-23`):** Optional user-global **`Interop`** provider (`opencode-zen` and `opencode-go`); Sharbh uses `metered` and `pack` names for its own sibling-repo `Sharbh Gateway` to avoid collisions.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Field | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `opencode.ai/zen/v1` | `UserGlobal` / `OrgMdm` | Blocked in repo configs | `BillingClass::MeteredPayg` |
| `opencode.ai/zen/go/v1` | `UserGlobal` / `OrgMdm` | Subject to upstream ToS | `BillingClass::QuotaPack` |
| `allow_paid_spillover` | `LlmRouter` | `false` (fail closed) | Blocks silent `Go` -> `Zen` overage |
| `QuotaWindowKind` | `pool.rs` | `Burst`, `Rolling5h`, `Rolling7d`, `Rolling30d` | `status = 'cooldown'`, zero fault increment |
| `User-Agent` | `srx-proxy` | Honest Sharbh identifier | Zero spoofing; surface `403` clearly |

---

## Developer Workflow Analysis

1. **Configure in `UserGlobal`:** Developer imports an official Console API key into the OS keyring under `opencode-zen` or `opencode-go` (never inside repo `.srx/config.toml`).
2. **Select billing profile:** Routine open-weight work targets `opencode-go` (`QuotaPack`); occasional frontier escalations target `opencode-zen` (`MeteredPayg`) with explicit approval.
3. **Handle rolling window exhaustion:** When `opencode-go` returns a rolling window limit, `srx-llm` records `QuotaDepleted` with the reset timestamp and falls back to `LocalFree` by default.
4. **Prevent silent billing surprises:** With `allow_paid_spillover = false`, a depleted `Go` window never drains `Zen` credits silently.
5. **Surface `Refinery` availability cleanly:** Parallel waves treat exhausted `Go` windows as `AvailabilityHold`, not `CodeDefect`.

---

## Empirical Metrics and Benchmarks

* **Public pricing snapshot:** OpenCode Go advertised around `~$10/mo`, Go Plus `~$40/mo`, and Go Teams `~$20/member/mo` (`Undisclosed` exact rolling window token ceilings).
* **Zen per-token rates:** Vary by upstream model (`Undisclosed` fixed markup formula; live rates live in Console).
* **Latency and KV-cache hit rate:** `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Third-party proxy hop:** Prompts and source code pass through OpenCode Console infrastructure before upstream model vendors.
* **No wire-verifiable `ZDR` or route attestation:** Callers cannot cryptographically verify upstream retention or host identity from standard responses.
* **Third-party client ToS risk:** Flat-rate `Go` subscriptions may restrict non-OpenCode clients via `User-Agent` or policy checks.
* **Wire-dialect mismatch:** GPT-5/Codex routes use `/zen/v1/responses`, which is staged for `sse.rs` expansion outside Phase 0.
* **CVEs and advisories:** Hosted proprietary SaaS; no standalone NVD CVE applies directly as of `2026-12-23`.

---

## Architectural Trade-offs and Limitations

1. **Closed hosted service:** No self-hostable server binary or open routing weights ship for Console Zen or Go.
2. **Opaque rolling caps:** Undisclosed rolling-window formulas complicate exact pre-flight capacity planning for parallel agent waves.
3. **No local/offline mode:** Both endpoints fail completely under `AirgapLocal`.
4. **Multi-dialect complexity:** Callers must match model families across `/chat/completions`, `/messages`, and `/responses`.
5. **Adverse-selection pressure:** Heavy parallel fleets can trigger upstream throttling or tighter limits on flat-rate tiers.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple single-key access to frontier (`Zen`) and predictable monthly open-weight coding (`Go`); select free models for smoke tests. |
| **Weaknesses** | Proprietary closed SaaS; opaque rolling-window caps; third-party intermediary hop; `/v1/responses` dialect variance; no offline support. |
| **Opportunities** | Give existing OpenCode subscribers clean `UserGlobal` `Interop` inside Sharbh while avoiding silent paid overage. |
| **Threats** | Upstream ToS blocks on third-party clients; pricing or quota changes without notice; accidental repo-config endpoint hijacking. |

### Strategic Takeaways

* **SO:** Support `opencode-zen` and `opencode-go` cleanly as optional `UserGlobal` `Interop` targets for developers who already hold Console accounts.
* **WO:** Fix `pool.rs` rolling-window handling and `allow_paid_spillover = false` so `Go` limits recover cleanly without permanent quarantine or surprise charges.
* **ST:** Keep honest `User-Agent` disclosure, reject repo-level overrides, and name Sharbh's own sibling-repo Gateway modes `metered` and `pack` to avoid brand confusion.
* **WT:** Build Sharbh's own pure-Rust `MIT` self-hostable `Sharbh Gateway` with signed `X-Srx-Route-Attestation` headers and transparent `wholesale_usd_micros` caps.

---

## Competitive Positioning and TCO

| Dimension | OpenCode Zen / Go (`Proprietary` `Interop`) | `OpenRouter` (`Proprietary` `Interop`) | `Sharbh Gateway` (`MIT` Sibling Repo) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Console PAYG (`Zen`); ~$10–$40/mo (`Go`) | `~5.5-8%` credit fee + token cost | Self-hostable `MIT`; `metered` / `pack` | Zero lock-in |
| **Idle Footprint** | Cloud SaaS | Cloud SaaS | Pure-Rust `hyper` + `rustls` | Lean binary |
| **Offline / Air-Gap** | Blocked (cloud-only) | Blocked (cloud-only) | Local models default; self-hostable | Local-first |
| **Quota Transparency** | Opaque rolling window | Credit balance | `X-Srx-Quota-*` + `wholesale_usd_micros` | Explicit headroom |
| **Sharbh Status** | Optional `UserGlobal` `Interop` | Optional `UserGlobal` `Interop` | Self-hostable `MIT` (post-GA hosted) | User trust root |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Daily OpenCode Subscriber** | Reuse an existing `Go` plan inside Sharbh | `429` window hits quarantine accounts permanently | Low (drop-in keyring key) | `QuotaDepleted` auto-recovery + local fallback |
| **Occasional Frontier User** | Pay per token without monthly seat fees | Separate API keys across vendors | Low (`opencode-zen` `MeteredPayg`) | Explicit `allow_paid_spillover = false` |
| **Privacy-Sensitive Team** | Eliminate closed SaaS proxy hops | Prompts traverse third-party Console | Low (swap to direct BYOK or `srx-gateway`) | Self-hostable `MIT` `Sharbh Gateway` |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo config overrides `opencode-zen` `base_url` | `ConfigWeakenDenied` for repo `[llm.providers.*]` | Low |
| **Tampering** | Upstream substitutes cheaper model silently | Log returned model ID and `CacheMissReason::UpstreamHostChanged` | Medium on unattested SaaS |
| **Repudiation** | Disputed `Zen` credit burn after `Go` cap | `allow_paid_spillover = false` + `compute_receipts.ext_jcs` | Low |
| **Information Disclosure** | Prompts retained by unverified upstream host | `ZdrAssurance::Unverified` / `SelfReportedAggregator` labels; `AirgapLocal` default | Medium |
| **Denial of Service** | First 5h `429` causes permanent quarantine or retry storm | `QuotaDepleted` timed backoff up to `31 d`; zero fault increment | Low |
| **Elevation of Privilege** | Worker reads API key or spoofs client identity | Keyring injection in `srx-proxy`; honest `User-Agent`; `srx_zen_` / `srx_go_` prefix scan | Low |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **First 5h `429` quarantines `Go` account** | High | High | Premature loss of paid window | `status = 'cooldown'`, `reason_code = "quota_5h"` | Auto-recover at `until_ns` |
| **Silent `Go` -> `Zen` paid spillover** | High | Medium | Surprise token charges | `BillingClass` router guard | Block when `allow_paid_spillover = false`; fall back local |
| **Upstream `403` blocks third-party client** | Medium | Medium | `opencode-go` unavailable | `PermissionDenied { status: 403 }` | Show ToS disclosure; switch to direct BYOK or local |
| **Missing `/v1/responses` breaks GPT-5 route** | Medium | Medium | Route error on Zen OpenAI models | Dialect check | Stage `/v1/responses` parser in `sse.rs` post-Phase 0 |
| **Parallel `Refinery` wave drains `Go` window** | Medium | High | Active wave pauses | `QuotaWindowExhausted` | Emit `AvailabilityHold`; finish locally or approve `metered` |

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines pay-as-you-go frontier access (`Zen`) and flat-rate open-weight daily coding (`Go`) under one Console API key.
* Lowers onboarding friction for developers who prefer one consolidated bill and select free models for smoke tests.

### How Sharbh Outperforms or Uses It

* **First-class `UserGlobal` `Interop`:** Registers `opencode-zen` (`MeteredPayg`) and `opencode-go` (`QuotaPack`) in `StaticModelCatalog` with fail-closed `allow_paid_spillover = false` (`ADR-0014`).
* **Rolling-window quota correctness:** Replaces permanent quarantine on long `429` delays with auto-recovering `QuarantineState::QuotaDepleted` (`status = 'cooldown'`, `reason_code = "quota_*"`, `consecutive_faults = 0`).
* **Self-hostable `MIT` alternative:** Specifies `Sharbh Gateway` (`metered` and `pack` in `SharbhDev/sharbh-gateway`) with transparent `wholesale_usd_micros` caps, zero payload logging, and Ed25519 `X-Srx-Route-Attestation` headers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never spoof another client's `User-Agent` to bypass subscription terms of service.
* Never spill exhausted monthly subscription windows onto paid pay-as-you-go credits silently.
* Never depend on a closed proprietary SaaS gateway for default or offline ADE workflows.

---

## Primary Sources

* [OpenCode Official Site](https://opencode.ai)
* [OpenCode Zen Documentation](https://opencode.ai/docs/zen)
* [OpenCode Go Overview](https://opencode.ai/go)
* [OpenCode Open-Source Repository (`anomalyco/opencode`, `MIT`)](https://github.com/anomalyco/opencode)

---

## Cross-References

* [OpenCode Dossier (`MIT` CLI/ADE, Track 4 `Supersede`)](../opencode/README.md)
* [OpenRouter Dossier](../openrouter/README.md)
* [Hugging Face Dossier](../huggingface/README.md)
* [Dedicated Platforms Design](../../design/platforms.md)
* [ADR-0014: Dedicated Platforms](../../adr/0014-platforms.md)
* [Auth Rotation Feature Spec](../../features/auth.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Design Directory Index](../README.md)
