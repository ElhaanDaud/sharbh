# Bifrost (`maximhq/bifrost`)

* **Category:** Track 9 — Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Source Repository:** `https://github.com/maximhq/bifrost`
* **Access and License:** Open-source **`Apache-2.0`**
* **Language / Stack:** Go HTTP gateway supporting 20+ LLM providers, semantic caching, load balancing, and automatic failover
* **Sharbh Verdict:** **`Interop`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `maximhq/bifrost` | SPDX `Apache-2.0` | release `ent-v2.9.2-base` | stars `10,552` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Bifrost is an OpenAI-compatible AI gateway written in Go. It centralizes multi-provider access, caching, and key failover for teams.

* **Multi-provider unification:** Routes 20+ providers (OpenAI, Anthropic, AWS Bedrock, Google Vertex, and others) behind one HTTP API.
* **Semantic caching:** Returns cached responses for similar prompts to cut duplicate API spend and latency.
* **Key pooling and failover:** Balances requests across multiple keys and routes around exhausted quotas or failing upstream endpoints.
* **Low-overhead Go proxy:** Avoids Python runtime bottlenecks found in legacy gateways.

---

## Architectural Trade-offs and Limitations

* **Out-of-process Go runtime:** Adding a Go gateway on a single developer laptop introduces an extra network hop, daemon, and supervision surface.
* **Duplicated resilience state:** Running Bifrost beside `srx-llm` duplicates retry timers, cooldown maps, and circuit breakers unless one layer delegates.
* **No local ADE context awareness:** External HTTP gateways lack visibility into Sharbh's `Cedar` taint labels, Task DAG priority, or `srx-oracle` barriers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Offers a clean `Apache-2.0` team gateway alternative to supply-chain-compromised Python proxies such as `LiteLLM`.
* Combines semantic caching and multi-key failover in a single fast Go binary.

### How Sharbh Outperforms or Uses It

* **Optional team `Interop` endpoint:** Teams that already run Bifrost can point Sharbh's user-global provider config to it behind `AgentPolicyGate`.
* **Native Rust routing locally:** Solo developers need zero Go gateway. `srx-llm` handles multi-key pinning, fallback ladders, and 5 SQLite circuit breakers in Rust.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory external Go proxy processes for single-machine development.
* Split retry and circuit-breaker state across two uncoordinated control layers.

---

## Cross-References

* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [Feature Matrix](../../features/matrix.md)
* [Portkey Gateway Dossier](../portkey-gateway/README.md)
* [LiteLLM Dossier](../litellm/README.md)
* [Design Directory Index](../INDEX.md)
