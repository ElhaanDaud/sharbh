# CLIProxyAPI (`router-for-me/CLIProxyAPI`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source Repository:** `https://github.com/router-for-me/CLIProxyAPI`
* **Access and License:** Open-source **`MIT`** (code license only; upstream endpoint use carries provider ToS risk)
* **Language / Stack:** Go HTTP proxy wrapping CLI and IDE OAuth flows as OpenAI-, Gemini-, and Claude-compatible REST APIs
* **Sharbh Verdict:** **`Disqualified`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `router-for-me/CLIProxyAPI` | SPDX `MIT` | release `v8.1.32` | stars `61,008` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

CLIProxyAPI exposes consumer CLI and IDE tool sessions (Claude Code, ChatGPT Codex, Antigravity, Grok Build) as unified REST endpoints.

* **Multi-account pooling:** Stores multiple logged-in accounts and distributes requests via round-robin, fill-first, or weighted rotation.
* **Cluster scheduling:** Companion tools (`CLIProxyAPIHome`) centralize token distribution and failover across nodes.
* **Unified protocol shim:** Translates incompatible vendor CLI auth and streaming formats into standard OpenAI, Anthropic, or Gemini HTTP routes.

---

## Architectural Trade-offs and Limitations

* **Provider Terms of Service risk:** Re-exposing consumer subscription or IDE OAuth sessions through a proxy risks account bans and sudden endpoint revocations.
* **Centralized credential blast radius:** Pooling multiple third-party OAuth tokens in one Go proxy widens credential-theft impact on compromise.
* **KV-cache destruction:** Round-robin rotation across accounts breaks server-side prompt cache prefix hits and inflates total billable token volume.
* **Brittle upstream coupling:** Unofficial vendor endpoints change without notice, breaking CI and automated overnight runs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrates strong demand for unified multi-account quota pooling and fill-first or weighted rotation across developer tools.

### How Sharbh Outperforms or Uses It

* **Official ToS-compliant credentials only:** Sharbh supports official BYO API keys, enterprise OIDC/STS/`SPIRE` workloads, and sanctioned OAuth flows exclusively.
* **Host-sealed multi-account rotation:** Sharbh implements fill-first, weighted, and `sticky-cache` rotation natively inside its host credential proxy without wrapping unofficial IDE sessions.
* **Optional BYO `ACP` escape hatch:** Users who hold vendor CLI subscriptions run those CLIs out-of-process through official `ACP` bridges, never by scraping OAuth tokens.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unofficial OAuth scraping and subscription-pooling proxies that violate vendor terms.
* Centralized plaintext multi-account token pools in an external Go daemon.
* Naive round-robin strategies that drop prompt KV-cache hits.

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [OpenCode Auth Rotation Plugins Dossier](../opencode-auth-plugins/README.md)
* [Bifrost Dossier](../bifrost/README.md)
* [Design Directory Index](../INDEX.md)
