# OpenCode Auth Rotation Plugins and Core Audit

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode) | [bulutmuf/opencode-failover](https://github.com/bulutmuf/opencode-failover) | [NoeFabris/opencode-antigravity-auth](https://github.com/NoeFabris/opencode-antigravity-auth)
* **Access & License:** Open-source **`MIT`** (core `opencode v2.6.4` and listed rotation plugins; `OmO` companion uses excluded `SUL-1.0`)
* **Language / Stack:** TypeScript / Bun plugins plus `opencode-ai` Rust auth modules (`aws_sigv4.rs`, `google_adc.rs`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenCode Auth Rotation Plugins and Core Audit**
<!-- srx:research:start -->
* **Verified Snapshot:** local audit `opencode v2.6.4` (`MIT`) + ecosystem rotation plugins (`opencode-balancer`, `opencode-failover`, `opencode-antigravity-auth`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `opencode auth login` manages single-account provider credentials; plugins hook CLI calls. |
| **TUI** | Full | `/connect` menu inside OpenCode TUI selects providers and enters API keys or OAuth flows. |
| **Desktop GUI** | Indirect | Inherited by OpenCode desktop wrappers without dedicated pool dashboards. |
| **IDE** | Indirect | Used alongside editor integrations (`opencode.nvim`, ACP bridges) consuming the same SQLite store. |
| **Web** | None | No standalone credential-pool management portal ships. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Direct API-key login:** `opencode auth login anthropic --method key` bypasses deprecated community packages such as `opencode-anthropic-auth`.
* **Source-verified `AccountTable` schema:** `opencode/packages/core/src/account/sql.ts` defines `access_token` and `refresh_token` as plaintext `text().notNull()` columns, with `AccountStateTable` storing only one `active_account_id`.
* **Fallback gap in `route/auth.ts`:** `opencode/packages/ai/src/route/auth.ts` executes `Credential.orElse()` strictly on `MissingCredentialError`, skipping HTTP `429`, `529`, or quota errors.
* **Missing pool in `opencode-ai`:** `opencode/packages/ai-rs/crates/opencode-ai/src/auth/` holds `aws_sigv4.rs` and `google_adc.rs` only, without cooldown timers or cache pinning.

---

## Core Concepts and Technical Mechanisms

* **Alias-based failover (`@thelioo/opencode-balancer`, `MIT`):** Maps aliases (`work`, `personal`, `backup`) and switches accounts on HTTP `429`, `500`, `502`, `503`, `504`, or `529`.
* **Cooldown quarantine (`bulutmuf/opencode-failover`, `MIT`):** Separates transient `429` rate limits from exhausted or revoked keys via exponential backoff timers.
* **Sticky dual-pool routing (`NoeFabris/opencode-antigravity-auth`, `MIT`):** Tracks sticky accounts and separate quota pools per model family (targets unofficial IDE OAuth channels).
* **Fallback ladders (`@usful/opencode-multi-model-fallback`, `@calvinti12/opencode-key-rotator`):** Replays failed prompts across ordered fallback models and agent preference lists.
* **Intent-based profiles (`OmO`, `SUL-1.0`):** Groups model chains under profiles (`Capable`, `Deep Work`) while relying on external plugins or proxies for credential rotation.

```mermaid
flowchart LR
    Agent["OpenCode Agent Request"] --> Core["route/auth.ts (Single active_account_id)"]
    Core --> Sql["AccountTable (Plaintext SQLite Tokens)"]
    Core -. "MissingCredentialError only" .-> Fallback["No Native 429 Rotation"]
    Plugin["Community Rotation Plugins (TS/Bun)"] --> Switch["Alias Failover / Backoff Quarantine"]
    Switch --> Providers["Anthropic / OpenAI / Google APIs"]
```

---

## Empirical Metrics and Benchmarks

* **Prompt-cache discount impact:** Naive round-robin account rotation busts server-side prompt KV-cache prefixes, forfeiting `80-90%` cache discounts reported by major providers.
* **Refresh-race reproduction:** Concurrent subagent refresh collisions against single-use OAuth refresh tokens remain `Unmeasured` quantitatively inside Sharbh CI harnesses.
* **Failover latency vs. `srx-llm`:** Exact millisecond switchover overhead of Bun/TS plugin hooks versus in-process Rust pool routing remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext SQLite token storage:** Storing raw `access_token` and `refresh_token` columns unencrypted exposes credentials to any same-UID process reading local disk state.
* **Single-use OAuth refresh races:** Parallel subagents refreshing the same OAuth token concurrently revoke sibling sessions mid-run.
* **Unofficial OAuth ToS hazards:** IDE-channel scraping plugins (`opencode-antigravity-auth`) risk account suspension and break abruptly on private endpoint changes.
* **Plugin deprecation churn:** Third-party auth packages (such as `opencode-anthropic-auth`) become unmaintained and force migration back to built-in CLI commands.
* **Costly KV-cache thrashing:** Rotating keys per request instead of pinning by prefix hash multiplies token billing on long coding sessions.

---

## Architectural Trade-offs and Limitations

* **No OS keyring integration:** Core SQLite storage trades hardware-backed secret protection for convenience.
* **Fragmented plugin surface:** Credential rotation logic spreads across independent npm packages with inconsistent error semantics.
* **Zero local-model spillback:** Plugins swap between cloud keys rather than degrading gracefully onto on-device inference (`srx-llm`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps multi-agent runs alive across HTTP `429` and `5xx` outages via cooldown quarantine and fallback ladders.
* Distinguishes transient rate-limit backoff from dead or revoked API keys.

### How Sharbh Outperforms or Uses It

* **OS-keyring host egress proxy (`srx-sandbox`):** Seals API keys and OAuth tokens in the OS keyring; zero bearer tokens appear in SQLite tables or child process environments (`ADR-0004`, `ADR-0006`, `FF-LLM-002`).
* **Cache-affinity sticky pinning (`srx-llm`):** Defaults to `sticky-cache` pinning keyed on session and prefix hash, rotating only on proactive header exhaustion, `429`, `529`, or auth errors (`ADR-0001`, `ADR-0002`).
* **Single-flight atomic OAuth refresh:** Guards PKCE and DPoP refresh operations with one Rust mutex so parallel Task DAG workers never invalidate sibling sessions (`ADR-0003`).
* **Intent ladders + local spillback:** Pairs ordered profiles (`Quick`, `Standard`, `Deep`, `Verify`, `Local-Private`) with local inference fallback and 5 SQLite circuit breakers (`ADR-0005`, `ADR-0007`, `ADR-0008`).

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
