# OmO / Oh My OpenAgent (`code-yeongyu/oh-my-openagent`) & `senpi`

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies & Planning Harnesses (with `senpi` tracked in Track 4 as `Interop`)
* **Source Repository:** External GitHub repo `https://github.com/code-yeongyu/oh-my-openagent` (formerly *Oh My OpenCode*; v5.x standalone `omo` CLI running on `senpi`, fork of `badlogic/pi-mono`)
* **Access & License:**
  * **`oh-my-openagent` / `OmO` (incl. `Kibitzer`/memory-core):** Source-available **Sustainable Use License 1.0 (`SUL-1.0`)** — permits internal business/personal/non-commercial use, **bars commercial redistribution**. **Clean-room boundary: zero code, prompt, or persona-text copying into MIT/Apache-2.0 Sharbh.**
  * **`senpi` (runtime fork of `pi-mono`):** Open-source, **MIT** (tracked separately as `Interop`).
* **Language / Stack:** TypeScript / Bun (`omo-ai` / `oh-my-openagent` npm packages); standalone `omo` CLI on `senpi`, plus legacy/companion plugin editions for OpenCode and Codex
* **Sharbh Verdict:** **Supersede** (clean-room pure-Rust reimplementation of the core orchestration mechanisms inside `srx-agent`, `srx-kernel`, and Apache-2.0 `EGM`; zero `SUL-1.0` code bundled)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `code-yeongyu/oh-my-openagent` | SPDX `NOASSERTION` | release `v5.1.164` | stars `71,603` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Fork Evolution: Plugin -> Standalone `omo` on `senpi`
* Originally shipped as *Oh My OpenCode* (an OpenCode plugin), v5.x broke past plugin host limits by migrating to its own standalone harness (`omo`) running atop **`senpi`** (an MIT fork of `badlogic/pi-mono`).
* Continues offering plugin compatibility paths for OpenCode and Codex while treating native `omo` as primary.

### Core Orchestration Mechanisms
* **`ultrawork` (`ulw`) & `mass ulw`:** Single prompt triggers a coordinated execution loop that decomposes goals, explores the repo, delegates subtasks across parallel worker agents, and runs diagnostics until completion (`mass ulw` expands large assignments into parallel dependency graphs).
* **Multi-model profiles & fallback chains:** Maps task intents (*Capable*, *Deep Work*, etc.) or exact models to ordered fallback chains so provider rate limits or outages switch automatically to the next tier without aborting the run.
* **Specialized subagent roles:** Separates main orchestrator (*Sisyphus*) from domain builders and read-only specialists (*Hephaestus*, *Prometheus*, *Explore*, *Librarian*).
* **`/hyperplan`:** Multi-persona adversarial cross-critique (`deep`, `ultrabrain`, `artistry`) stress-testing plans before execution.
* **`Kibitzer` sidecar memory:** Resident read-only sidecar agent recalling past session context and nudging the active agent when it approaches repeated mistakes.
* **`OmO Herdr DAG`:** Live visual Directed Acyclic Graph monitoring parallel agent execution, dependencies, and status.

---

## Architectural Trade-offs & Limitations

1. **`SUL-1.0` license barrier:** Non-OSI commercial redistribution ban prevents bundling, linking, or redistributing OmO code or prompts inside an `MIT OR Apache-2.0` open-source ADE.
2. **TypeScript/Bun runtime overhead & zero OS sandboxing:** Inherits Node/Bun memory footprint and lacks kernel-level Landlock/microVM confinement, `Cedar` policy enforcement, and blind-holdout verification.
3. **Unchecked multi-agent token burn:** Parallel `mass ulw` fan-out across frontier models lacks Sharbh's persistent 5-breaker SQLite cost/clean-rate guardrails and local-first `llguidance` routing.
4. **Persona-prompt fragility:** Relies heavily on prompt personas rather than compiled Rust Task DAG IR, single-active-lease claiming, and typed information barriers.

---

## How Sharbh Surpasses or Uses This

### What Makes OmO Effective Today
* Workflow patterns for single-prompt multi-model coordination: `ultrawork`/`mass ulw` DAG fan-out, provider rate-limit fallback chains, `/hyperplan` adversarial critique, `Kibitzer` read-only mistake-prevention sidecar, and `Herdr` live DAG visualization.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Deterministic Rust Task DAG IR (`srx-kernel`):** Supersedes `mass ulw` and `Herdr DAG` with a single SQLite-WAL-backed Task DAG IR enforcing single-active-lease claiming (`UNIQUE WHERE released_at IS NULL`), `ChangeId`-keyed checkpoints, and live GPU/TUI DAG telemetry fed by `OSC 7501` and `AdeSpanEvent` streams.
* **Multi-model fallback chains inside `srx-llm`:** Routes intents across local (`mistral.rs`, `llama-server`, `mlx-lm`, `Exo`) and remote providers with automatic rate-limit fallback, circuit breakers, and cost-per-clean-task caps — without TypeScript/Bun overhead.
* **Clean-room adversarial planning via Apache-2.0 `EGM`:** Replaces `/hyperplan` with Sharbh's native 7-skill Elephant-Goldfish Model (fresh context-free Goldfish reviewers with zero conversation summary) plus `egm-drift-report`.
* **Native `Kibitzer`-style read-only advisory sidecar:** Runs a strictly read-only, zero-tool-write watcher inside `srx-agent` querying `srx-index` + `srx-audit.db` + `.srx/taste.md` to inject bounded warnings before repeated failure patterns — governed by `TrustRank` non-amplification so memories can never escalate privileges.
* **Strict `MIT OR Apache-2.0` distribution:** Zero `SUL-1.0` code, prompts, or personas copied.

### Structural Weaknesses Sharbh Refuses to Inherit
* `SUL-1.0` non-OSI commercial redistribution restrictions.
* Bun/TS runtime overhead and unsandboxed multi-agent execution.
* Unbounded parallel token spend lacking persistent SQLite circuit breakers.
* Prompt-only delegation without OS mount-namespace holdout isolation or formal verification lanes.

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Auth Rotation Plugins](../opencode-auth-plugins/README.md)
* [Auth Rotation and Routing Feature Spec](../../features/auth.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 7, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
