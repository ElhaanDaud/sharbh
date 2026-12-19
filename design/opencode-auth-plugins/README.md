# OpenCode Auth Rotation Plugins and Core Audit

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Sources Inspected:** Local checkout `opencode/` (`v2.6.4`, `MIT`), `@thelioo/opencode-balancer` (`MIT`), `bulutmuf/opencode-failover` (`MIT`), `NoeFabris/opencode-antigravity-auth` (`MIT`), `@usful/opencode-multi-model-fallback`, and `@calvinti12/opencode-key-rotator`
* **Access and License:** Open-source **`MIT`** (core and listed plugins)
* **Language / Stack:** TypeScript / Bun plugins plus `opencode-ai` Rust auth modules (`aws_sigv4.rs`, `google_adc.rs`)
* **Sharbh Verdict:** **`Supersede`**

---

## Source-Verified Audit of OpenCode `v2.6.4`

Local inspection of the checked-out `opencode/` repository confirms three structural gaps in native credential rotation:

* **Plaintext SQLite token storage:** `opencode/packages/core/src/account/sql.ts` stores `access_token` and `refresh_token` as plaintext `text().notNull()` columns inside `AccountTable`. `AccountStateTable` tracks only one `active_account_id`.
* **No runtime `429` rotation in `route/auth.ts`:** `opencode/packages/ai/src/route/auth.ts` implements `Credential.orElse()`, which falls back only on `MissingCredentialError`. It does not rotate credentials on HTTP `429`, `529`, or quota exhaustion.
* **No pool manager in `opencode-ai`:** `opencode/packages/ai-rs/crates/opencode-ai/src/auth/` holds `aws_sigv4.rs` and `google_adc.rs` only. It lacks multi-account pools, cooldown timers, and cache-affinity pinning.

### Ecosystem Plugins and `OmO` Pattern

* **`@thelioo/opencode-balancer` (`MIT`):** Adds aliases (`work`, `personal`, `backup`) and switches accounts on `429`, `500`, `502`, `503`, `504`, or `529`.
* **`bulutmuf/opencode-failover` (`MIT`):** Separates transient `429` cooldowns from dead or exhausted keys using exponential backoff quarantine.
* **`NoeFabris/opencode-antigravity-auth` (`MIT`):** Tracks sticky accounts and dual quota pools per model family. Note: targets an unofficial IDE OAuth channel with ToS risk.
* **`@usful/opencode-multi-model-fallback` and `@calvinti12/opencode-key-rotator`:** Replay failed prompts across ordered fallback models and agent-specific preference ladders.
* **`OmO` (`SUL-1.0`):** Defines intent profiles (`Capable`, `Deep Work`) with ordered model fallback chains. It still depends on OpenCode plugins or external proxies for credential rotation.

---

## Architectural Trade-offs and Limitations

* **Naive round-robin busts prompt KV caches:** Rotating accounts on every request invalidates provider-side prompt cache prefixes, losing `80–90%` cache discounts.
* **Plaintext credential exposure:** Storing OAuth refresh tokens in unencrypted SQLite files increases local theft risk across same-UID tools.
* **Race conditions on token refresh:** Parallel subagents refresh the same single-use OAuth refresh token simultaneously and invalidate sibling sessions.
* **Unofficial OAuth ToS risk:** IDE-channel OAuth plugins risk account suspension and break silently when vendors change internal endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps long multi-agent runs alive across HTTP `429` and `5xx` outages through cooldown quarantine and model fallback ladders.
* Distinguishes temporary rate limits from permanently invalid or exhausted keys.

### How Sharbh Outperforms or Uses It

* **OS-keyring vault in host egress proxy:** Sharbh seals API keys and OAuth tokens in the OS keyring. Zero bearer tokens sit in plaintext SQLite or child environments.
* **Cache-affinity sticky pinning:** Sharbh defaults to `sticky-cache` pinning per session/prefix hash. It switches accounts only on proactive header exhaustion, `429`, `529`, or auth failure.
* **Single-flight OAuth refresh:** One Rust mutex-guarded refresher rotates PKCE/DPoP tokens atomically so parallel DAG workers never revoke each other.
* **Integrated `OmO`-style fallback + local spillback:** `ade-llm-worker` pairs ordered intent ladders (`Quick`, `Standard`, `Deep`, `Verify`, `Local-Private`) with local LLM fallback and 5 SQLite circuit breakers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Plaintext `access_token` and `refresh_token` columns inside workspace SQLite tables.
* Naive round-robin rotation that destroys server-side prompt KV-cache discounts.
* Unofficial IDE OAuth scraping plugins that violate provider terms of service.

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [OmO Dossier](../omo/README.md)
* [OpenCode Core Dossier](../opencode/README.md)
* [CLIProxyAPI Dossier](../cliproxyapi/README.md)
* [Design Directory Index](../INDEX.md)
