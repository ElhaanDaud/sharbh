# CLIProxyAPI (`router-for-me/CLIProxyAPI`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [router-for-me/CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI)
* **Access & License:** Open-source **`MIT`** (code license only; proxying consumer OAuth subscriptions carries provider ToS and ban risk)
* **Language / Stack:** **Go** HTTP proxy translating vendor CLI/IDE OAuth sessions to OpenAI-, Gemini-, and Claude-compatible REST APIs
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CLIProxyAPI** (`router-for-me/CLIProxyAPI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `router-for-me/CLIProxyAPI` | SPDX `MIT` | release `v8.1.34` | stars `61,075` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go binary with login, proxy server, and management flags. |
| **TUI** | None | Logs stream to stdout; configuration runs via YAML or web UI. |
| **Desktop GUI** | None | No native desktop app in the core repo. |
| **IDE** | Partial | Third-party editors point base URLs at the proxy. |
| **Web** | Partial | Built-in or companion Web Management Center for logs, tokens, and analytics. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auth & runtime flags:** `--login`, `--codex-login`, `--claude-login`, `-no-browser`, and `--password <pwd>` drive initial OAuth onboarding and management setup.
* **Config keys (`config.yaml`):** `remote-management.allow-remote`, `remote-management.secret-key`, and per-profile `proxy_url` control remote admin exposure and egress routing.
* **Management headers:** Accepts `Authorization: Bearer <key>` or `X-Management-Key` on management routes; `CLIProxyAPIHome` wraps multi-node pooling.

---

## Core Concepts & Technical Mechanisms

CLIProxyAPI wraps consumer CLI and IDE tool logins (`Claude Code`, `ChatGPT Codex`, `Gemini CLI`, `Antigravity`, `Grok Build`) behind unified `REST` endpoints so third-party editors call them without raw API keys.

* **Multi-provider `OAuth` wrapping:** Authenticates against vendor developer CLIs and exposes their quotas as `OpenAI`, `Anthropic`, and `Gemini` `HTTP` routes.
* **Multi-account pooling:** Rotates requests across multiple connected accounts per provider using round-robin, fill-first, or weighted failover.
* **Cluster scheduling companion:** Pairs with `CLIProxyAPIHome` to centralize token distribution and health failover across multiple proxy nodes.
* **Universal schema translation:** Converts streaming `SSE` payloads, tool calls, and multimodal image inputs into standard `Chat Completions` contracts.
* **Model aliasing:** Remaps logical client model names to alternate vendor models for background subagents or fallback tiers.
* **`TLS` fingerprint cloaking:** Uses `utls` with `HelloChrome_Auto` over `HTTP/2` and header replication (`applyCloaking`) to imitate first-party CLI traffic.
* **Per-account outbound proxies:** Assigns distinct `proxy_url` values per auth profile to keep egress IP addresses stable across requests.
* **Management API and dashboard:** Ships a web management center for live logs, structured `config.yaml` editing, `OAuth` token status, and usage stats.
* **`bcrypt` management authentication:** Hashes plaintext startup management keys with `bcrypt` and writes the digest back into `config.yaml`.
* **Brute-force lockout guard:** Tracks failed management auth attempts per client IP and applies a temporary ~`30`-minute ban after `5` consecutive failures.
* **Compatible downstream clients:** Feeds `Cursor`, `Continue`, `Cline`, `Windsurf`, and `Roo Code` through standard `OpenAI`-compatible base URLs.

```mermaid
flowchart LR
    IDE["Third-Party Editors (Cursor / Cline / Roo)"] --> API["CLIProxyAPI Go HTTP Server"]
    Admin["Operator Browser"] --> Mgmt["Management API (bcrypt + IP Ban)"]
    API --> Pool["Account Pool & Failover"]
    Pool --> Cloak["TLS Cloaking (utls) + Per-Auth proxy_url"]
    Cloak --> Vendor["Claude Code / Codex / Gemini / Antigravity"]
```

---

## Release Notes and Feature Evolution

* **`v8.1.32` (`61,008` stars, pushed `2026-12-20`):** Active `MIT` `Go` release offering multi-account `OAuth` pooling, `CLIProxyAPIHome` cluster failover, `utls` `HelloChrome_Auto` cloaking, `bcrypt` management auth, and `5`-attempt IP bans.
* **Provider enforcement escalation:** Vendor ToS enforcement suspended accounts routing `Gemini CLI`/`Antigravity` or `Claude` subscriptions through unofficial proxies.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to ToS violation/ban risk, `utls` fingerprint cloaking, and centralized `OAuth` credential blast radius.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--login` / `--codex-login` / `--claude-login` | CLI auth | Captures consumer `OAuth` tokens | Official `BYOK` / `OIDC` / `STS` / `SPIRE` |
| `remote-management.allow-remote` | `config.yaml` | Exposes remote admin API | Local peer-credentialed UDS only |
| `remote-management.secret-key` | `config.yaml` | `bcrypt`-hashed management key | OS keychain sealed credentials |
| `proxy_url` | Per profile | Pins outbound IP per account | Host egress proxy allowlist |
| `X-Management-Key` | Header | Authenticates admin endpoints | Local `Cedar` capability tokens |

---

## Developer Workflow Analysis

1. **Scrape logins:** Operator runs `--codex-login` / `--claude-login` / `--login` to store consumer CLI `OAuth` tokens in the Go proxy.
2. **Pool & cloak:** Proxy rotates requests across accounts with `utls` `HelloChrome_Auto`, `applyCloaking`, and per-account `proxy_url`.
3. **Expose REST:** Downstream editors call standard OpenAI/Gemini/Claude base URLs, hitting account-ban or KV-cache thrashing risks.
4. **Sharbh approach:** Uses ToS-compliant `BYOK`, `OIDC`/`STS`/`SPIRE`, and OS-keychain sealing inside `srx-llm` with `sticky-cache` prefix routing, leaving vendor CLIs strictly as optional out-of-process `ACP` escape hatches.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no reproducible throughput, p99 latency, or memory-per-account benchmarks (`Unmeasured` proxy overhead).
* **Adoption baseline:** `v8.1.32` holds `61,008` GitHub stars with active commits pushed `2026-12-20`.
* **Security lockout parameter:** Management API locks out source IPs for approximately `30` minutes after `5` consecutive invalid authentication attempts.

---

## Security Posture, CVEs, and User Pain Points

* **Provider ToS violation and account bans (pain point):** Google has suspended accounts routing Gemini CLI or Antigravity quotas through third-party proxies; Anthropic restricts routing arbitrary clients through subscription credentials.
* **Cloaking arms race (pain point):** Relying on `utls` fingerprint imitation and `applyCloaking` header mimicry indicates brittle adversarial coupling that breaks whenever vendors update detection rules.
* **Centralized credential blast radius:** Storing multiple high-value `OAuth` refresh tokens inside one Go daemon widens impact if `remote-management.allow-remote` is misconfigured.
* **Prompt KV-cache thrashing:** Naive round-robin rotation splits consecutive turns across accounts, destroying prefix KV-cache hits and inflating effective token burn.
* **Sudden CI failures:** Unofficial upstream endpoint changes halt automated runs without deprecation windows.
* **CVEs and advisories:** No specific NVD CVE entries verified for `v8.1.32` as of `2026-12-20`; remote admin exposure and token theft remain the top operational risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proves demand for multi-account quota pooling and fill-first fallback (`61,008` stars, `v8.1.32`, `MIT`); ships `bcrypt` admin auth and `5`-attempt IP bans. |
| **Weaknesses** | Proxying consumer `OAuth` violates provider ToS (account bans); brittle `utls` `applyCloaking` mimicry; centralized refresh-token risk; naive round-robin trashes KV-cache. |
| **Opportunities** | Building ToS-compliant `sticky-cache`, fill-first, and weighted `BYOK`/`OIDC`/`STS`/`SPIRE` routing inside `srx-llm` with OS-keychain sealing. |
| **Threats** | Permanent user account bans, compromised multi-account `OAuth` pools via misconfigured `allow-remote`, and sudden upstream protocol breaks. |

### Strategic Takeaways

* **SO:** Ship ToS-compliant `BYOK`, `OIDC`/`STS`/`SPIRE`, and `sticky-cache` prefix routing natively inside `srx-llm` (`FF-LLM-004`).
* **WO:** Let users with vendor CLI subscriptions invoke those official CLIs strictly out-of-process over `ACP` without extracting `OAuth` tokens.
* **ST:** Exclude `router-for-me/CLIProxyAPI` and all `utls` cloaking proxies strictly from Sharbh (`ADR-0001`, `ADR-0006`).
* **WT:** Never centralize plaintext multi-account `OAuth` refresh tokens inside a network-reachable proxy.

---

## Competitive Positioning and TCO

| Dimension | `CLIProxyAPI` (`MIT` Proxy) | `Official ACP Escape Hatch` | `Sharbh` (`srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` code + ToS ban risk | User subscription (compliant) | `MIT` core (`$0` + `BYOK`) | Zero ban risk |
| **Idle Footprint** | Go HTTP server + web UI | User-installed official CLI | `<50 MB` local `srxd` | Zero proxy daemon |
| **Offline / Air-Gap** | Needs cloud `OAuth` tokens | Vendor-dependent | Full `AirgapLocal` default | Local-first |
| **KV-Cache Locality** | Broken under round-robin | Native official session | `sticky-cache` routing | High hit rate |
| **Sharbh Status** | **Disqualified** | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Power Multi-Account Dev** | Manage quotas without wasted burn. | Unofficial proxies risk account bans. | Low; configure official `BYOK` keys. | `sticky-cache` + fill-first `srx-llm`. |
| **Enterprise Security Lead** | Eliminate scraped `OAuth` token pools. | `allow-remote` exposes all creds. | Zero; excluded from Sharbh core. | OS keychain + `OIDC`/`STS`/`SPIRE`. |
| **Subscription CLI User** | Reuse paid CLI inside ADE cleanly. | Extracting tokens breaks ToS. | Zero via official `ACP` mode. | Out-of-process `ACP` escape hatch. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | `utls` `HelloChrome_Auto` mimics official CLI. | Vendor detection blocks it. | Zero spoofing; official APIs/`ACP` only. |
| **Tampering** | Misconfigured proxy edits `config.yaml` keys. | `bcrypt` key hash. | Local peer-credentialed UDS only. |
| **Repudiation** | Disputed account usage across pooled users. | Live web logs. | Per-task ledger in `srx-audit.db`. |
| **Information Disclosure** | Exposed `allow-remote` dumps all `OAuth` tokens. | `5`-attempt IP ban (`30m`). | OS keychain sealing; no network admin. |
| **Denial of Service** | Vendor ban suspends pooled accounts abruptly. | Weighted failover. | Official `BYOK` + local model fallback. |
| **Elevation of Privilege** | Stolen `X-Management-Key` takes over proxy. | `bcrypt` + IP ban. | No shared remote management daemon. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Provider suspends/bans user accounts** | Critical | High | Lost paid quotas & access | HTTP `403` / ban email | Stop scraping; use official APIs/`ACP`. |
| **Exposed remote admin leaks all tokens** | Critical | Medium | Multi-account breach | Auth log spike | Revoke all tokens; disable `allow-remote`. |
| **Round-robin destroys KV-cache hits** | Medium | High | Higher latency & token burn | Low cache hit rate | Switch to `sticky-cache` routing. |
| **Vendor defeats `utls` fingerprint mimic** | High | High | Sudden CI/editor outage | HTTP `403`/`429` | Use sanctioned `ACP` or official APIs. |
| **Upstream schema change breaks shim** | Medium | High | Tool-call decode failure | Parse error | Official provider adapters in `srx-llm`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-account CLI subscribers and third-party editor users (`Cursor`, `Cline`, `Roo Code`) who pool consumer OAuth logins into REST APIs. |
| **Positioning & Messaging** | Go HTTP proxy converts `Claude Code`, `Codex`, and `Gemini CLI` logins into unified OpenAI/Claude/Gemini endpoints with failover. |
| **Distribution & Acquisition Channels** | Viral `MIT` GitHub repository (`61,075` stars, `v8.1.34`), `cliproxyapi.org` documentation, and companion `CLIProxyAPIHome` node pooling. |
| **Pricing, Packaging & Monetization** | Free `MIT` Go binary (`$0`); operators arbitrage consumer AI subscriptions instead of paying metered API rates (`Undisclosed` commercial hosting). |
| **Sales Motion & Adoption Loop** | Developers run `--codex-login` or `--claude-login`, aim editor base URLs at localhost, and scale multi-node pools via `CLIProxyAPIHome`. |
| **Ecosystem, Partnerships & Moats** | Large `61K+` star base, `utls` `HelloChrome_Auto` cloaking, and drop-in REST compatibility across five rival editors drive rapid viral adoption. |
| **Retention, Expansion & Risks** | Multi-account fill-first failover retains heavy users; provider ToS bans, `allow-remote` token leaks, and KV-cache thrashing trigger sudden outages. |

### Sharbh Counter-GTM Playbook

* Remove provider ToS account-ban risk, brittle `utls` fingerprint cloaking, and centralized `OAuth` token pools from Sharbh stacks (`ADR-0001`, `ADR-0006`).
* Migrate multi-account pooling to ToS-compliant `BYOK`, `OIDC`/`STS`/`SPIRE`, OS-keychain sealing, and `sticky-cache` routing in `MIT` `srx-llm` (`FF-LLM-004`, `ADR-0004`).
* Keep paid CLI subscriptions strictly out-of-process over sanctioned `ACP` (`ADR-0008`) with `srx-audit.db` usage logs and zero `utls` traffic mimicry.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves strong developer demand for multi-account quota pooling, fill-first fallback, and unified routing across coding tools.
* Ships `bcrypt`-hashed admin credentials and IP brute-force throttling out of the box.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, wraps, or recommends unofficial OAuth-scraping proxies inside its `MIT` ADE (`ADR-0001`, `ADR-0006`).
* **ToS-compliant host proxy:** `srx-llm` supports official BYO API keys, enterprise OIDC/STS/`SPIRE`, and sanctioned OAuth flows with OS-keychain sealing (`ADR-0004`, `ADR-0007`, `FF-LLM-004`).
* **Cache-aware rotation:** Native fill-first, weighted, and `sticky-cache` routing preserve prompt KV-cache prefix hits without rotating mid-session (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Sanctioned `ACP` escape hatch:** Users with vendor CLI subscriptions invoke those CLIs out-of-process over `ACP` rather than extracting OAuth tokens (`ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* TLS-fingerprint cloaking (`utls`) or unofficial header mimicry to bypass vendor API boundaries.
* Centralizing plaintext multi-account OAuth token pools inside a network-reachable Go proxy.
* Round-robin rotation policies that destroy server-side prompt cache locality.

---

## Primary Sources

* [router-for-me/CLIProxyAPI GitHub repository](https://github.com/router-for-me/CLIProxyAPI)
* [CLIProxyAPI official documentation](https://cliproxyapi.org)
* [CLIProxyAPI management API configuration](https://help.router-for.me)

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [OpenCode Auth Rotation Plugins Dossier](../opencode-auth-plugins/README.md)
* [Bifrost Dossier](../bifrost/README.md)
* [Design Directory Index](../README.md)
