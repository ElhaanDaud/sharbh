# OpenCode Auth Rotation Plugins and Core Audit

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode) | [bulutmuf/opencode-failover](https://github.com/bulutmuf/opencode-failover) | [NoeFabris/opencode-antigravity-auth](https://github.com/NoeFabris/opencode-antigravity-auth)
* **Access & License:** Open-source **`MIT`** (core `opencode v2.6.4` and listed rotation plugins; `OmO` companion uses excluded `SUL-1.0`)
* **Language / Stack:** TypeScript / Bun plugins plus `opencode-ai` Rust auth modules (`aws_sigv4.rs`, `google_adc.rs`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenCode Auth Rotation Plugins and Core Audit**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,930` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `opencode auth login` manages single-account credentials; plugins hook CLI requests. |
| **TUI** | Full | `/connect` menu in OpenCode TUI selects providers and enters API keys or OAuth flows. |
| **Desktop GUI** | Partial | Inherited by OpenCode desktop wrappers without dedicated pool dashboards. |
| **IDE** | Partial | Reused by `opencode.nvim` and ACP bridges reading the same SQLite store. |
| **Web** | None | No standalone credential-pool portal ships. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Direct API-key login:** `opencode auth login anthropic --method key` bypasses deprecated packages such as `opencode-anthropic-auth`.
* **Source-verified `AccountTable` schema:** `opencode/packages/core/src/account/sql.ts` stores `access_token` and `refresh_token` as plaintext `text().notNull()`, with one `active_account_id`.
* **Fallback gap (`route/auth.ts`):** `Credential.orElse()` runs strictly on `MissingCredentialError`, skipping HTTP `429`, `529`, or quota errors.
* **Rust auth module gap:** `opencode-ai/src/auth/` holds `aws_sigv4.rs` and `google_adc.rs` only, without cooldowns or cache pinning.

---

## Core Concepts & Technical Mechanisms

* **Alias-based failover (`@thelioo/opencode-balancer`, `MIT`):** Maps aliases (`work`, `personal`, `backup`) and switches on `429`, `500`, `502`, `503`, `504`, or `529`.
* **Cooldown quarantine (`bulutmuf/opencode-failover`, `MIT`):** Separates transient `429` limits from revoked keys via exponential backoff timers.
* **Sticky dual-pool routing (`NoeFabris/opencode-antigravity-auth`, `MIT`):** Tracks sticky accounts and quota pools per model (targets unofficial `IDE` `OAuth` channels).
* **Fallback ladders (`opencode-multi-model-fallback`, `opencode-key-rotator`):** Replays failed prompts across ordered fallback models and preference lists.
* **Intent-based profiles (`OmO`, `SUL-1.0`):** Groups model chains (`Capable`, `Deep Work`) while outsourcing key rotation to external plugins.
* **Plaintext `AccountTable` storage:** Keeps raw `access_token` and `refresh_token` unencrypted in `SQLite` `text().notNull()` columns.
* **Single `active_account_id` constraint:** Core `AccountStateTable` holds only one active account without multi-account pooling.
* **Narrow `Credential.orElse()` trigger:** Handles only `MissingCredentialError`, ignoring live HTTP `429`/`529` exhaustion errors.
* **KV-cache discount exposure:** Naive round-robin key rotation busts prompt prefix caches, losing `80-90%` provider discounts.
* **Concurrent `OAuth` refresh race:** Parallel subagents refreshing single-use `OAuth` tokens simultaneously revoke sibling sessions mid-run.

```mermaid
flowchart LR
    Agent["OpenCode Agent Request"] --> Core["route/auth.ts (Single active_account_id)"]
    Core --> Sql["AccountTable (Plaintext SQLite Tokens)"]
    Core -. "MissingCredentialError only" .-> Fallback["No Native 429 Rotation"]
    Plugin["Community Rotation Plugins (TS/Bun)"] --> Switch["Alias Failover / Backoff Quarantine"]
    Switch --> Providers["Anthropic / OpenAI / Google APIs"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`opencode v2.6.4` core audit** | Verified plaintext `AccountTable` and `MissingCredentialError`-only fallback. | Exposed concrete security and pooling gaps for `srx-llm`. |
| **Community rotation plugins** | Shipped `opencode-balancer`, `opencode-failover`, and `opencode-key-rotator` (`MIT`). | Filled HTTP `429`/`529` gap externally in TS/Bun. |
| **`opencode-anthropic-auth` retirement** | Replaced deprecated package with `opencode auth login anthropic --method key`. | Highlighted third-party auth plugin churn risk. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Command / Table | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `opencode auth login <p> --method key` | CLI | Adds direct API key credentials without deprecated plugins. |
| `/connect` | TUI overlay | Selects active provider and completes login or key entry. |
| `AccountTable` / `AccountStateTable` | SQLite | Stores plaintext tokens and a single `active_account_id`. |
| Plugin alias maps | TS/Bun config | Maps `work`, `personal`, `backup` keys and backoff timers. |

---

## Developer Workflow Analysis

1. **Authenticate provider:** Operator runs `opencode auth login` or `/connect` to store keys in SQLite.
2. **Add rotation plugin:** User installs `opencode-balancer` or `opencode-failover` to handle `429`/`529` limits.
3. **Map aliases & ladders:** Config orders fallback accounts and model profiles across work/personal pools.
4. **Hit transient quota error:** Plugin quarantines the rate-limited key and retries on the next alias.
5. **Debug stale tokens:** Parallel subagents risk refresh races or broken KV-cache prefixes across switches.

---

## Empirical Metrics and Benchmarks

* **Prompt-cache discount impact:** Naive round-robin rotation busts KV-cache prefixes, forfeiting `80-90%` cache discounts reported by major providers.
* **Refresh-race reproduction:** Concurrent subagent collisions on single-use OAuth refresh tokens remain `Unmeasured` inside Sharbh CI.
* **Switchover latency vs. `srx-llm`:** Bun/TS plugin hook latency vs. in-process Rust pool routing remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext SQLite tokens:** Unencrypted `access_token`/`refresh_token` columns expose credentials to any same-UID process.
* **Single-use OAuth refresh races:** Concurrent subagents refreshing one token invalidate sibling sessions mid-run.
* **Unofficial OAuth ToS risk:** IDE-channel scraping plugins (`opencode-antigravity-auth`) risk account suspension and break abruptly.
* **Plugin deprecation churn:** Third-party auth plugins go unmaintained, forcing manual migration.
* **KV-cache billing blowup:** Rotating keys per request instead of pinning by prefix hash multiplies token costs.
* **CVE record:** No verified single CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Practical `429`/`529` cooldown quarantine, alias failover, and ordered fallback ladders keep multi-agent runs alive. |
| **Weaknesses** | Plaintext SQLite tokens; no single-flight OAuth lock; KV-cache busting on naive rotation; unofficial OAuth ToS risk; fragmented npm plugins. |
| **Opportunities** | Native Rust pooling with OS-keyring custody and `sticky-cache` pinning slashes both security risk and token spend. |
| **Threats** | Built-in `srx-llm` + `srx-sandbox` removes every community plugin gap inside one audited `MIT` binary. |

### Strategic Takeaways

* Default to `sticky-cache` pinning keyed on session + prefix hash inside `srx-llm`, rotating only on exhaustion or `429`/`529`.
* Seal all API keys and OAuth tokens inside the OS keyring behind a single-flight Rust refresh mutex.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **OpenCode plugins (`TS`/`Bun`)** | `MIT` plugins (`OmO` `SUL-1.0`) | External Bun/npm plugins (`Unmeasured` ms); cloud keys only | Zero license fee; `80-90%` cache-discount loss on naive rotation |
| **External proxy gateways** | Mixed OSS/proprietary | Separate local/cloud proxy daemon | Added ops/credential-concentration risk |
| **Sharbh (`srx-llm` + `srx-sandbox`)** | Pure-Rust **`MIT`** built-in pool | In-process Rust + OS keyring; local spillback (`Airgap-Local`) | Zero license cost; preserves prompt KV-cache discounts |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Heavy multi-agent user** | Survive `429`/`529` rate limits without losing prompt cache discounts. | Low switching cost: configure `sticky-cache` intent ladders inside `srx-llm`. |
| **Security engineer** | Remove plaintext `access_token` / `refresh_token` rows from disk SQLite. | Strong push to OS-keyring + host egress proxy in `srx-sandbox`. |
| **Enterprise / team lead** | Avoid unofficial OAuth scraping plugins that risk account bans. | Immediate switch to official BYOK/PKCE single-flight flows. |

---

## STRIDE Threat Model

| Threat | Mechanism in OpenCode Auth | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Plaintext SQLite tokens can be copied by any same-UID process. | Store secrets exclusively inside the OS keyring behind `srx-sandbox`. |
| **Tampering** | Concurrent OAuth refreshes corrupt single-use refresh tokens. | Guard PKCE/DPoP refreshes with one Rust single-flight mutex. |
| **Repudiation** | Plugin switches hide which account or fallback ran a task. | Log non-secret account alias and route reason in `srx-audit.db`. |
| **Information Disclosure** | Bearer tokens sit inside SQLite and child subprocess envs. | Inject keys only in the host egress proxy; strip child envs. |
| **Denial of Service** | `429`/`529` storms stall single-account `route/auth.ts`. | Apply cooldown quarantine, ordered ladders, and local spillback. |
| **Elevation of Privilege** | Unofficial third-party npm auth plugins run arbitrary JS code. | Remove external auth plugins; own pooling natively in `MIT` Rust. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel subagents kill OAuth session** | High | High | `401` refresh error | Serialize refreshes via one Rust single-flight mutex. |
| **Round-robin rotation busts KV cache** | Medium | High | Cache-hit metric drop | Default to `sticky-cache` prefix pinning in `srx-llm`. |
| **Same-UID malware reads SQLite tokens** | Critical | Medium | Disk audit | Seal all keys inside OS keyring; zero plaintext SQLite tokens. |
| **Unofficial OAuth plugin breaks/bans acct** | High | High | `403` / ToS notice | Support official API keys and compliant OAuth flows only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Heavy multi-agent `OpenCode` operators hitting HTTP `429` or `529` limits who juggle work, personal, and backup provider credentials. |
| **Positioning & Messaging** | Grassroots `MIT` TypeScript/Bun plugins (`opencode-failover`, `opencode-balancer`, `opencode-key-rotator`) patching core `route/auth.ts` pooling gaps. |
| **Distribution & Acquisition Channels** | npm package installs, GitHub repositories alongside `anomalyco/opencode` (`234,930` stars), and `/connect` or `opencode auth login` workflows. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` community plugins (`OmO` companion uses excluded `SUL-1.0`); indirect token savings depend on preserving provider prompt caches. |
| **Sales Motion & Adoption Loop** | Developers hit `429` errors under single `active_account_id` limits, install community failover npm packages, and share alias configs across teams. |
| **Ecosystem, Partnerships & Moats** | Fast npm plugin hooks and model fallback ladders solve immediate rate-limit outages before core upstream SQLite schema updates land. |
| **Retention, Expansion & Risks** | Plaintext `AccountTable` SQLite tokens, concurrent OAuth refresh races, unofficial IDE OAuth ban risk, and `80-90%` KV-cache discount loss drive churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target users losing `80-90%` prompt-cache discounts to round-robin rotation or suffering concurrent subagent `401` OAuth refresh revocations.
* **Migration and proof-of-value:** Replace npm auth plugins and plaintext SQLite tokens with built-in `srx-llm` `sticky-cache` pinning, single-flight OAuth locks, `srx-sandbox` OS-keyring proxy injection, and 5 SQLite circuit breakers (`ADR-0001`–`ADR-0008`, `FF-LLM-002`).
* **Counter-messaging:** Keep multi-account resilience and ordered intent ladders inside one audited `MIT` Rust binary with zero plaintext disk tokens or ToS-violating OAuth scrapers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps multi-agent runs alive across HTTP `429` and `5xx` outages via cooldown quarantine and fallback ladders.
* Distinguishes transient rate-limit backoff from dead or revoked API keys.

### How Sharbh Outperforms or Uses It

* **OS-keyring host egress proxy (`srx-sandbox`):** Seals API keys and OAuth tokens in the OS keyring; zero bearer tokens appear in SQLite or child envs (`ADR-0004`, `ADR-0006`, `FF-LLM-002`).
* **Cache-affinity sticky pinning (`srx-llm`):** Defaults to `sticky-cache` pinning keyed on session and prefix hash, rotating only on proactive exhaustion, `429`, `529`, or auth errors (`ADR-0001`, `ADR-0002`).
* **Single-flight OAuth & local spillback:** Guards PKCE/DPoP refreshes with one Rust mutex and pairs ordered intent ladders (`Quick`, `Standard`, `Deep`, `Verify`, `Local-Private`) with 5 SQLite circuit breakers (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never store plaintext `access_token` or `refresh_token` columns inside workspace SQLite files.
* Never rotate accounts round-robin in ways that invalidate prompt KV-cache prefixes.
* Never ship or endorse unofficial IDE OAuth scraping plugins that violate provider terms.

---

## Primary Sources

* [anomalyco/opencode Repository](https://github.com/anomalyco/opencode)
* [OpenCode Auth Documentation](https://opencode.ai/docs/providers/)
* [bulutmuf/opencode-failover Repository](https://github.com/bulutmuf/opencode-failover)
* [NoeFabris/opencode-antigravity-auth Repository](https://github.com/NoeFabris/opencode-antigravity-auth)

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [OmO Dossier](../omo/README.md)
* [OpenCode Core Dossier](../opencode/README.md)
* [CLIProxyAPI Dossier](../cliproxyapi/README.md)
* [Design Directory Index](../README.md)
