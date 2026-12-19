# ADR-0006: Agent Runtime and LLM Transport

* **Status:** Accepted
* **Date:** 2026-12-19
* **Scope:** `srx-agent` loop and `srx-llm` `LlmTransport`

## Context

Linking multiple LLM SDKs or agent frameworks creates duplicate HTTP stacks, mismatched retry logic, and inflated binaries. Sharbh keeps `<50 MB` idle RSS, rolling MSRV `1.92.0+` (latest stable `1.100.x`), `rustls`-only TLS, and zero API keys in child environments.

Candidates include `opencode-ai` (`MIT`), `genai` (`MIT OR Apache-2.0`), `Goose` `oi-kit` (`Apache-2.0`), and a custom `reqwest` client.

## Decision

Sharbh builds a **first-party pure-Rust agent loop** inside `srx-agent`. Sharbh adopts **`opencode-ai`** (`MIT`, `packages/ai-rs/`) as the single **`LlmTransport`** backend inside `srx-llm`.

`srx-llm` calls `.no_auth()` and routes traffic strictly through Sharbh's host local-CA credential-injecting egress proxy. Sharbh forbids `.from_env()` secret reads inside sandboxed workers and blocks `openssl-sys` via `cargo tree`.

## Consequences

### Positive

* Ships 38 feature-gated providers (`all-providers`), bundled `models.dev` metadata, SSE/WebSocket/Bedrock framing, and prompt-cache deltas.
* Enforces Rust Edition 2024, Cargo resolver 3, rolling MSRV `1.92.0+` (above `opencode-ai` `1.88.0`), `#![deny(unsafe_code)]`, `await_holding_lock = "deny"`, and `rustls` defaults.
* Includes deterministic `tear-pbt` property tests and `opencode-ai-replay` cassette fixtures for offline CI.
* Keeps Sharbh's Task DAG IR, `Cedar` policy, `CAS` compaction, and `srx-oracle` holdouts decoupled from external agent loops.

### Trade-offs and Mitigations

* `opencode-ai` is pre-1.0 (`0.1.1`) and iterates rapidly. Sharbh pins exact revisions and isolates signatures behind the `LlmTransport` trait.
* Optional `websocket` feature pulls `tokio-tungstenite 0.30` with `rustls-tls-native-roots`. CI verifies no `openssl-sys` enters the graph.
* Default `.from_env()` helpers conflict with secret-free worker rules. CI lints block `.from_env()` calls across worker crates.

## First-Party Library and Fork Path

If `opencode-ai` stalls, relaxes `unsafe` lints, or breaks proxy hooks, Sharbh may fork `MIT` `opencode-ai` with attribution. Sharbh may also build a first-party `srx-transport` crate over `reqwest`, `rustls`, `models.dev` catalog schemas, and `tear-pbt` cassette replay.

## Future Enhancements

* Add deterministic multi-provider rate-limit and outage fallback chains inside `srx-llm`.
* Pin prompt-cache prefixes and precompute background compaction at a `60k`-token lead.
* Route intents across local (`mistral.rs`, `llama-server`, `mlx-lm`, `Exo`) and remote APIs by cost-per-clean-task.
* Pair native `CAS` tool-output compaction (`read_cas_span`) with `<1k`-token minimal prompts to cut `ADEMark` token tax.
* Add speculative draft-conditioned `llguidance` decoding informed by [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2).

## Alternatives Rejected

* **`genai` (`MIT OR Apache-2.0`):** Solid standalone crate, but lacks `opencode-ai`'s coding-agent reasoning deltas, bundled `models.dev` catalog, and cassette replay fixtures.
* **`Goose` `oi-kit` (`Apache-2.0`):** Couples Sharbh's core loop to an external agent runtime rather than Sharbh's `Cedar` + `HolisticCheckpoint` kernel.
* **Custom `reqwest` stack initially:** Duplicates 38 provider parsers and streaming edge cases without differentiating Sharbh.
* **`async-openai` (`MIT`):** OpenAI-only coverage fails multi-provider and local-routing goals.

## Exit Trigger

Fork `opencode-ai`, build `srx-transport`, or switch to `genai` if `opencode-ai` stalls for 90 days, weakens `#![deny(unsafe_code)]`, or adds non-permissive dependencies.

## Cross-References

* [ADR Index](./README.md)
* [`opencode-ai` Dossier](../design/opencode-ai/README.md)
* [OpenCode Dossier](../design/opencode/README.md)
* [Constrained Decoding Paper (`2603.03305v2`)](https://arxiv.org/abs/2603.03305v2)
* [ADE Landscape Matrix](../design/landscape.md)
