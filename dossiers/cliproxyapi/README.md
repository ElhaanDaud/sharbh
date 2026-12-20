# CLIProxyAPI (`router-for-me/CLIProxyAPI`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [router-for-me/CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI)
* **Access & License:** Open-source **`MIT`** (code license only; proxying consumer OAuth subscriptions carries provider ToS and ban risk)
* **Language / Stack:** **Go** HTTP proxy translating vendor CLI/IDE OAuth sessions to OpenAI-, Gemini-, and Claude-compatible REST APIs
* **Sharbh Verdict:** **`Disqualified`**
* **Source Entry:** **CLIProxyAPI** (`router-for-me/CLIProxyAPI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `router-for-me/CLIProxyAPI` | SPDX `MIT` | release `v8.1.32` | stars `61,008` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

CLIProxyAPI wraps consumer CLI and IDE tool logins (Claude Code, ChatGPT Codex, Gemini CLI, Antigravity, Grok Build) behind unified REST endpoints so third-party editors call them without raw API keys.

* **Multi-provider OAuth wrapping:** Authenticates against vendor developer CLIs and exposes their quotas as OpenAI, Anthropic, and Gemini HTTP routes.
* **Multi-account pooling:** Rotates requests across multiple connected accounts per provider using round-robin, fill-first, or weighted failover.
* **Cluster scheduling companion:** Pairs with `CLIProxyAPIHome` to centralize token distribution and health failover across multiple proxy nodes.
* **Universal schema translation:** Converts streaming SSE payloads, tool calls, and multimodal image inputs into standard Chat Completions contracts.
* **Model aliasing:** Remaps logical client model names to alternate vendor models for background subagents or fallback tiers.
* **TLS fingerprint cloaking:** Uses `utls` with `HelloChrome_Auto` over HTTP/2 and header replication (`applyCloaking`) to imitate first-party CLI traffic.
* **Per-account outbound proxies:** Assigns distinct `proxy_url` values per auth profile to keep egress IP addresses stable across requests.
* **Management API and dashboard:** Ships a web management center for live logs, structured `config.yaml` editing, OAuth token status, and usage stats.
* **Bcrypt management authentication:** Hashes plaintext startup management keys with bcrypt and writes the digest back into `config.yaml`.
* **Brute-force lockout guard:** Tracks failed management auth attempts per client IP and applies a temporary ~30-minute ban after 5 consecutive failures.
* **Compatible downstream clients:** Feeds Cursor, Continue, Cline, Windsurf, and Roo Code through standard OpenAI-compatible base URLs.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Go binary with login, proxy server, and management flags. |
| TUI | Not shipped | Logs stream to stdout; configuration runs via YAML or web UI. |
| Desktop GUI | Not shipped | No native desktop app in the core repo. |
| IDE | Client-only target | Third-party editors point base URLs at the proxy. |
| Web | Supported | Built-in or companion Web Management Center for logs, tokens, and analytics. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auth & runtime flags:** `--login`, `--codex-login`, `--claude-login`, `-no-browser`, and `--password <pwd>` drive initial OAuth onboarding and management setup.
* **Config keys (`config.yaml`):** `remote-management.allow-remote`, `remote-management.secret-key`, and per-profile `proxy_url` control remote admin exposure and egress routing.
* **Management headers:** Accepts `Authorization: Bearer <key>` or `X-Management-Key` on management routes; `CLIProxyAPIHome` wraps multi-node pooling.

---

## Architecture

```mermaid
flowchart LR
    IDE["Third-Party Editors (Cursor / Cline / Roo)"] --> API["CLIProxyAPI Go HTTP Server"]
    Admin["Operator Browser"] --> Mgmt["Management API (bcrypt + IP Ban)"]
    API --> Pool["Account Pool & Failover"]
    Pool --> Cloak["TLS Cloaking (utls) + Per-Auth proxy_url"]
    Cloak --> Vendor["Claude Code / Codex / Gemini / Antigravity"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no reproducible throughput, p99 latency, or memory-per-account benchmarks (`unmeasured` proxy overhead).
* **Adoption baseline:** `v8.1.32` holds `61,008` GitHub stars with active commits pushed `2026-12-20`.
* **Security lockout parameter:** Management API locks out source IPs for approximately `30` minutes after `5` consecutive invalid authentication attempts.

---

## Architectural Trade-offs, Security & User Pain Points

* **Provider ToS violation and account bans:** Google has suspended accounts routing Gemini CLI or Antigravity quotas through third-party proxies; Anthropic restricts routing arbitrary clients through subscription credentials.
* **Cloaking arms race:** Relying on `utls` fingerprint imitation and `applyCloaking` header mimicry indicates brittle adversarial coupling that breaks whenever vendors update detection rules.
* **Centralized credential blast radius:** Storing multiple high-value OAuth refresh tokens inside one Go daemon widens impact if `remote-management.allow-remote` is misconfigured.
* **Prompt KV-cache thrashing:** Naive round-robin rotation splits consecutive turns across accounts, destroying prefix KV-cache hits and inflating effective token burn.
* **Sudden CI failures:** Unofficial upstream endpoint changes halt automated runs without deprecation windows.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves strong developer demand for multi-account quota pooling, fill-first fallback, and unified routing across coding tools.
* Ships bcrypt-hashed admin credentials and IP brute-force throttling out of the box.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, wraps, or recommends unofficial OAuth-scraping proxies inside its `MIT` ADE.
* **ToS-compliant host proxy:** `srx-llm` supports official BYO API keys, enterprise OIDC/STS/`SPIRE`, and sanctioned OAuth flows with OS-keychain sealing.
* **Cache-aware rotation:** Native fill-first, weighted, and `sticky-cache` routing preserve prompt KV-cache prefix hits without rotating mid-session.
* **Sanctioned `ACP` escape hatch:** Users with vendor CLI subscriptions invoke those CLIs out-of-process over `ACP` rather than extracting OAuth tokens.

### Structural Weaknesses Sharbh Refuses to Inherit

* TLS-fingerprint cloaking (`utls`) or unofficial header mimicry to bypass vendor API boundaries.
* Centralizing plaintext multi-account OAuth token pools inside a network-reachable Go proxy.
* Round-robin rotation policies that destroy server-side prompt cache locality.

---

## Primary Sources

* [router-for-me/CLIProxyAPI GitHub repository](https://github.com/router-for-me/CLIProxyAPI)
* [CLIProxyAPI official documentation](https://cliproxyapi.org)
* [CLIProxyAPI management API configuration](https://help.router-for.me)

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [OpenCode Auth Rotation Plugins Dossier](../opencode-auth-plugins/README.md)
* [Bifrost Dossier](../bifrost/README.md)
* [Design Directory Index](../README.md)
