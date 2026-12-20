# SWE-agent / `mini-swe-agent`

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [SWE-agent/mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent)
* **Access & License:** Open-source, **MIT** *(original monolithic `SWE-agent` in maintenance mode; superseded by `mini-swe-agent`)*
* **Language / Stack:** Python (>=3.10), distributed via PyPI / `uv` (`uvx`); LiteLLM / OpenRouter / custom LLM routing; local execution, Docker, Podman, Singularity/Apptainer, or `bubblewrap` sandboxing
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SWE-agent / `mini-swe-agent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-agent/mini-swe-agent` | SPDX `MIT` | release `v3.1.0` | stars `10,702` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Radical Minimalism (~100 LOC Core Loop)
* Original `SWE-agent` introduced custom Agent-Computer Interface (ACI) viewing/editing tools, stateful shell sessions (`SWEEnv` + `SWE-ReX`), and YAML tool bundles.
* `mini-swe-agent` strips the harness down to roughly 100 lines of Python executing **stateless bash commands** via `subprocess.run`, extracting commands from markdown triple-backtick blocks, and maintaining a **flat linear message history** (>74% on SWE-bench Verified).

### Checkpointing & Eval Friendliness
* A flat, append-only linear history with independent per-turn commands simplifies trajectory inspection, deterministic checkpointing, replay, and downstream RL/fine-tuning export without complex tool-state serialization.

---

## Architectural Trade-offs & Limitations

* **Stateless shell resets:** Running each command in an isolated `subprocess.run` drops shell working-directory changes (`cd`), exported environment variables, and active virtualenvs between turns.
* **Fragile markdown code-block parsing:** Extracting shell commands via regex from triple-backtick fences breaks more easily than schema-constrained JSON or grammar-guided tool calling.
* **Python + LiteLLM supply-chain & runtime footprint:** Depends on Python (>=3.10) and `LiteLLM` (flagged in the landscape matrix for the 2026 supply-chain compromise risk) and lacks native AST/LSP tools, multi-agent worktree DAGs, or `Cedar` policies.
* **Linear-history context bloat:** Long debugging sessions accumulate verbose stdout/stderr in a flat transcript with no compaction, cache-safe summarization, or semantic repo-map pruning.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates that a minimal, low-overhead linear-history bash loop achieves competitive benchmark accuracy (>74% SWE-bench Verified) without bloated scaffolding.
* Flat trajectories are straightforward to checkpoint, inspect, audit, and feed into offline evaluation harnesses.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust minimal bash worker mode:** Ships an opt-in low-overhead linear-history mode inside `srx-agent` (~zero Python/Node overhead, `<40 MB` idle worker RSS) for benchmarking, headless CI runs, and local-model loops — zero `LiteLLM` or `uvx` supply-chain exposure.
* **Grammar-constrained tool emission:** Replaces brittle markdown fence parsing with native JSON/tool-calling or `llguidance` CFG/FSM-constrained output (eliminating malformed command extraction retries) and supports optional persistent PTY turns via `srx-pty`.
* **Built-in OS isolation and sanitized trajectory export:** Wraps every shell turn inside `srx-sandbox` (`Landlock` + `seccompiler` / `bwrap` / Seatbelt / microVM) with host egress proxies, and exports trajectories through Sharbh's tainted-data-scrubbed JSONL distillation pipeline (dropping `holdout_derived`, `secret_detected`, and `pii_detected` entries) rather than raw unredacted transcripts.
* **Direct escalation to full ADE capabilities:** Operators can switch the same `Task DAG IR` node from minimal bash mode to full LSP/SCIP/`ast-grep-core`/hash-anchored editing and `srx-oracle` blind holdouts when tasks span multiple files.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python + unpinned `uvx`/`LiteLLM` supply-chain dependency inside core evaluation or headless loops.
* Brittle markdown triple-backtick regex extraction and uncompacted linear transcripts overflowing small local LLM contexts.
* Unconfined host subprocess execution lacking `Cedar` authorization, egress tier enforcement, or deterministic rollback.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 17.2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
