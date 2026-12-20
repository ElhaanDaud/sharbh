# RA.Aid (`ai-christianson/RA.Aid`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [ai-christianson/RA.Aid](https://github.com/ai-christianson/RA.Aid)
* **Access & License:** Open-source, **Apache-2.0** *(low-maintenance cadence; last push `2026-01-30`)*
* **Language / Stack:** Python (`3.12`), `LangGraph`, `LangChain`, `LiteLLM`, `Rich`, `GitPython`, optional `Aider` backend (`--use-aider`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **RA.Aid** (`ai-christianson/RA.Aid`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ai-christianson/RA.Aid` | SPDX `Apache-2.0` | release `v0.30.2` | stars `2,223` | pushed `2026-01-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

RA.Aid (`v0.30.2`) is an open-source Python terminal coding agent built on `LangGraph` that splits software engineering tasks into three sequential autonomous stages: Research, Planning, and Implementation.

* **Three-stage `LangGraph` loop:** Executes explicit Research (codebase search and web queries), Planning (ordered task decomposition), and Implementation (multi-file edits and shell verification) phases backed by graph thread state.
* **Native file editing:** Originally delegated edits to `Aider`, then shifted to built-in direct editing tools while retaining `--use-aider` optionally.
* **Expert reasoning delegation:** Optionally calls a separate stronger reasoning model (such as OpenAI o-series) for hard architectural or debugging sub-problems.
* **Interactive chat mode (`--chat`):** Lets users converse with, redirect, or interrupt the agent mid-run (`Ctrl+C`) rather than launching strictly fire-and-forget jobs.
* **Shell and search tooling:** Runs shell commands, fuzzy search, and `ripgrep` queries directly against the local repository.
* **Safety confirmation and `--cowboy-mode`:** Prompts before executing shell commands by default; `--cowboy-mode` skips approvals for unattended local runs.
* **Multi-provider `BYOK` keys:** Supports `Anthropic`, `OpenAI`, `DeepSeek`, `OpenRouter`, and `Gemini` API keys through `LangChain`/`LiteLLM` adapters.
* **`MCP` client integration:** Added an `MCP` client in `v0.18.4` (March 2025) to connect external tool servers.
* **Basic Web UI and REST API:** Ships optional local web/API scaffolding alongside the primary Python CLI.
* **Supply-chain exposure (`LiteLLM`):** Pulls heavy Python frameworks (`LangChain`, `LangGraph`, `LiteLLM`, `GitPython`) flagged in Sharbh Section 17.2 and Section 18.2.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `ra-aid` Python CLI (`-m`, `--chat`, `--cowboy-mode`, `--use-aider`). |
| TUI | Partial | Styled `Rich` terminal logs and confirmation prompts; no full-screen multiplexer TUI. |
| Desktop GUI | None | No native desktop application. |
| IDE | None | Runs in external terminals; no native IDE extension or `ACP` server. |
| Web | Partial | Basic optional local Web UI and REST API added alongside CLI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Execution flags:** `--cowboy-mode` disables shell command approval prompts; `--chat` opens interactive steering; `--use-aider` switches file edits back to `Aider`.
* **Provider env vars:** Reads standard `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPENROUTER_API_KEY`, `DEEPSEEK_API_KEY`, and `GEMINI_API_KEY` environment variables.
* **Python environment:** Installs via `pip`/`uv` into Python `3.12` virtual environments pulling transitive `LangChain`, `LangGraph`, `LiteLLM`, and `GitPython` wheels.
* **Maintenance status:** Release `v0.30.2` and last commit (`2026-01-30`) reflect stagnant maintenance through 2026 compared to fast-moving pure-Rust and `ACP` harnesses.

---

## Architecture

```mermaid
flowchart LR
  User["Developer CLI / --chat"] --> LG["LangGraph State Machine (Python 3.12)"]
  LG --> R["Stage 1: Research (ripgrep / Web)"]
  R --> P["Stage 2: Planning (Task Breakdown)"]
  P --> I["Stage 3: Implementation (Direct Edit or --use-aider)"]
  I --> Tools["Shell + MCP Client + Expert Model"]
  Tools --> LLM["LangChain / LiteLLM Provider Layer"]
```

* Hardcoding three linear stages inside Python/`LangGraph` misses parallel worktree execution, prompt-cache layout ordering, context compaction, and kernel-level sandboxing.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,223` GitHub stars, release `v0.30.2`, pushed `2026-01-30`, license `Apache-2.0`.
* **Idle footprint:** Python `3.12` plus `LangChain`, `LangGraph`, and `LiteLLM` carries materially higher startup latency and idle RSS than Sharbh's `<40 MB` pure-Rust `srx-agent`.
* **Benchmark note:** Sharbh contains no local SWE-bench or Terminal-Bench run comparing RA.Aid `v0.30.2` against `srx-agent`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Stagnant maintenance cadence:** Nearly a year without active commits after `2026-01-30` leaves dependency pins and provider adapters drifting behind current models and protocols.
* **`LiteLLM` supply-chain surface:** Transitive PyPI dependency on `LiteLLM` introduces elevated supply-chain risk flagged in Sharbh Section 18.2 (2026 `LiteLLM` package compromise).
* **No OS kernel sandboxing:** Relying solely on interactive confirmation prompts (easily disabled via `--cowboy-mode`) provides zero `Landlock`, `seccomp`, Seatbelt, or microVM containment.
* **Missing `ACP` and compaction:** Lacks `ACP v2` server mode for IDE integration, prompt-cache layout stability, and automatic context compaction for long sessions.
* **Single-thread linear loop:** Cannot fan out isolated parallel subtasks across CoW `Git` worktrees.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early `Apache-2.0` example of splitting autonomous coding work into clear *Research, Planning, Implementation* phases backed by stateful graphs.
* Supports multi-provider `BYOK` keys, optional expert reasoning calls, and basic `MCP` client tools.
* Simple interactive `--chat` steering with `Ctrl+C` interruption.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded because its stagnant Python/`LangChain`/`LangGraph`/`LiteLLM` stack lacks `ACP`, OS sandboxing, and compaction, offering no runtime advantage over active pure-Rust designs.
* **Zero bundling or linkage:** Never enters Sharbh's Cargo graph, release archives, or default workflows.
* **Clean-room pure-Rust replacement:** Encodes *Research -> Plan -> Implement -> Verify -> Refinery* phases natively inside `srx-kernel`'s Task DAG IR paired with `srx-agent` (`<40 MB` idle RSS), cache-safe compaction, `srx-sandbox` confinement, and `srx-oracle` blind holdout verification.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python/`LangChain`/`LangGraph` dependency stack or `LiteLLM` supply-chain exposure.
* No prompt-only shell safety bypassed by `--cowboy-mode` instead of kernel sandboxing.
* No single-threaded linear agent loop lacking `ACP` and context compaction.

---

## Primary Sources

* [ai-christianson/RA.Aid GitHub repository](https://github.com/ai-christianson/RA.Aid)
* [ai-christianson/RA.Aid releases (v0.30.2)](https://github.com/ai-christianson/RA.Aid/releases)
* [Apache License 2.0 specification](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
