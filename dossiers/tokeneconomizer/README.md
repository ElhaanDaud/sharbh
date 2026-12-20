# TokenEconomizer

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** `https://github.com/microsoft/tokeneconomizer` (~9,507 stars; Microsoft Research, Microsoft Security, and UC Berkeley plugin)
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** Research plugin and external control plane for Claude Code, Copilot CLI, Codex, and Pi
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/TokenEconomizer` | SPDX `MIT` | release `v0.1.0` | stars `9,508` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Attaches as an external plugin and hook layer around supported CLI agents. |
| **TUI** | None | No interactive terminal UI for policy review or skill inspection. |
| **Desktop GUI** | None | No native desktop interface. |
| **IDE** | None | No IDE plugin or visual budget view. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Black-box cost control:** TokenEconomizer lowers token spend without model fine-tuning or agent source changes. It observes finished repository sessions to steer future runs.
* **Micro-skills injection:** The controller extracts verified repository facts, test commands, and environment hints from past runs. It injects compact micro-skills at session start to avoid repeat discovery.
* **Unused tool pruning:** Telemetry identifies tool schemas that agents never call in a repository. The control plane omits those schemas to shrink prompt overhead.
* **Failure-loop intervention:** Pattern checks detect repeated edit-and-fail cycles. The plugin injects corrective guidance to break unproductive retry loops.
* **Reported SWE-Bench savings:** Evaluations on 277 SWE-Bench tasks report 18.4% to 30.9% lower mean cost. Pass@1 task success stays broadly comparable.

---

## Architectural Trade-offs and Limitations

* **KV-cache invalidation risk:** Dynamic micro-skill edits and per-session tool pruning mutate the prompt prefix. Prefix changes invalidate provider KV-caches and raise input-token bills on cached providers.
* **Stored-injection attack surface:** Auto-extracted micro-skills persist across sessions. One poisoned session output or hostile repository file can plant durable prompt injections into future runs.
* **Blind tool removal:** Omission of rarely used tools can hide critical recovery or security tools during edge-case failures.
* **External plugin fragility:** Wrappers around closed CLIs depend on brittle lifecycle hooks rather than first-party planner state.
* **No provenance audit UI:** Developers lack a native UI to review, diff, sign, or revoke learned micro-skills.

---

## How Sharbh Surpasses or Uses This

### What Makes TokenEconomizer Effective Today

* Cuts repeat repository discovery, bloated tool definitions, and retry loops without model weight changes.
* Demonstrates repeatable black-box cost drops across multiple agents and repositories.
* Separates cost policy from base model prompts via three clear mechanisms.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Cache-stable prefix discipline:** `srx-router` keeps system prompts and core tool lists immutable to preserve KV-cache hits. It appends variable context after cache breakpoints.
* **Verified, signed memory gates:** `srx-memory` quarantines extracted hints in untrusted storage. Human approval or deterministic `srx-oracle` checks promote facts before injection.
* **Native loop circuit-breaker:** `srx-orchestrator` tracks edit-and-fail hashes in Rust and halts stalled workers with zero extra LLM calls.
* **Capability-aware tool load:** On-demand MCP tool discovery keeps base schemas small without hiding required security tools.

### Structural Weaknesses Sharbh Refuses to Inherit

* Dynamic prefix mutations that defeat KV-cache economics on modern LLM providers.
* Unreviewed persistent micro-skills that create stored prompt-injection paths across sessions.
* Hook-based black-box wrappers without deterministic loop detection or approval UI.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
