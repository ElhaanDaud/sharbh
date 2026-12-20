# Promptfoo

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [promptfoo/promptfoo](https://github.com/promptfoo/promptfoo)
* **Access & License:** **MIT** *(acquired by OpenAI on March 9, 2026; maintainers stated the repository remains open source and multi-provider)*
* **Language / Stack:** TypeScript / Node.js CLI driven by YAML configuration files
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Promptfoo**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `promptfoo/promptfoo` | SPDX `MIT` | release `0.128.0` | stars `28,643` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Promptfoo is a local-first YAML-driven CLI for prompt evaluation matrices, regression assertions, and automated adversarial red-teaming.

* **Comparative eval matrices:** Runs parameterized prompt/model matrices across hosted and local providers (including Ollama and OpenAI-compatible servers) with deterministic assertions and LLM-graded checks.
* **Automated red-teaming:** Includes probing plugins for prompt injection, jailbreak resilience, policy bypass, and data exfiltration tests.
* **Governance shift (March 9, 2026):** Acquired by OpenAI for planned integration into OpenAI Frontier. While the repository stays `MIT` and multi-provider as of late 2026, corporate ownership introduces a long-term neutrality watch item.

---

## Architectural Trade-offs & Limitations

* **Node.js/npm runtime overhead:** Requires an external JavaScript runtime out-of-process from Rust; unpinned `npx promptfoo` execution violates Sharbh's supply-chain pinning rules.
* **Post-acquisition neutrality risk:** Feature prioritization, cloud integrations, or telemetry defaults under OpenAI ownership require ongoing review despite current `MIT` licensing.
* **CI/batch orientation:** Built for offline YAML test matrices rather than continuous runtime policy enforcement or Rust-native verification envelopes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Concise YAML configuration for side-by-side prompt regression testing across multiple models, including local zero-egress endpoints.
* Built-in adversarial prompt-injection and jailbreak probe suites useful as an auxiliary security check in CI pipelines.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Users who maintain existing Promptfoo YAML suites can run a pinned local Promptfoo CLI behind explicit CLI boundaries, `AgentPolicyGate`, and the host egress proxy (for example targeting local `mistral.rs` endpoints).
* **Vendor-independent core verification:** Sharbh keeps all runtime prompt-injection defenses, tool authorization (`Cedar` policies), and task verification (`srx-oracle` + `VerificationEnvelope`) natively in pure Rust with zero dependency on OpenAI-owned tooling.
* **No unpinned `npx` installs:** Sharbh forbids auto-installing or invoking floating `npx` packages; Promptfoo remains strictly optional and user-installed.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never adds Node.js/npm as a core dependency or bundles Promptfoo into Sharbh release artifacts.
* Never ties core eval, red-teaming, or policy gating roadmaps to a single model vendor's acquired CLI.
* Keeps solo local workflows fully functional offline without Promptfoo present.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
