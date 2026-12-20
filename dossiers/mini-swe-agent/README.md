# SWE-agent / `mini-swe-agent`

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [SWE-agent/mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent)
* **Access & License:** Open-source, **MIT** (original monolithic `SWE-agent` in maintenance mode; superseded by `mini-swe-agent`)
* **Language / Stack:** Python (`>=3.10`, distributed via PyPI / `uv` / `uvx`), stateless `subprocess.run` bash loop, `LiteLLM` / `OpenRouter` / custom routing, Docker / Podman / Singularity / `bubblewrap` / Modal sandboxes
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SWE-agent / `mini-swe-agent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-agent/mini-swe-agent` | SPDX `MIT` | release `v3.1.0` | stars `10,702` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`mini-swe-agent` (`v3.1.0`) serves as the official minimalist bash-only evaluation harness for `SWE-bench Verified`, replacing the heavier original `SWE-agent` (`SWEEnv` + `SWE-ReX` + custom ACI tools) with ~100 lines of Python.

* **Single-tool minimalism (Bash only):** Drops custom file-viewing/editing ACI abstractions in favor of a plain ReAct loop executing shell strings extracted from Markdown triple-backtick blocks.
* **Stateless `subprocess.run` turns:** Runs every command inside an independent Python subprocess rather than keeping a persistent shell session open.
* **Trivial sandbox swapping:** Because each step executes one bash string, swapping local execution for `docker exec`, Podman, Singularity/Apptainer, `bubblewrap`, or cloud sandboxes (`Modal`) requires replacing one execution hook.
* **Flat linear message history:** Maintains one identical append-only transcript shared between internal trajectory logging and the LLM prompt — avoiding separate state serialization.
* **Apples-to-apples benchmark baseline:** Evaluates raw LLM problem-solving without model-specific native tool-calling APIs (achieving >74% resolved on `SWE-bench Verified`).
* **Eval-friendly checkpointing:** Independent commands and flat history simplify trajectory replay, inspection, debugging, and downstream RL/fine-tuning dataset export.
* **Historical contrast with `SWE-agent`:** Moves away from stateful `SWEEnv` containers and YAML ACI bundles that added scaffolding variance across model comparisons.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Python CLI (`mini`, `mini-extra`) distributed via PyPI and `uvx` for interactive or batch benchmark runs. |
| TUI | Partial | Lightweight terminal progress/status output; no full-screen multiplexer TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | No IDE extension. |
| Web | Partial | Trajectory inspector scripts and external `SWE-bench` leaderboards. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment backend switch:** Selects local `subprocess.run`, Docker, Podman, Singularity/Apptainer, `bubblewrap`, or remote `Modal` execution per run config.
* **YAML config templates:** Prompt templates, model IDs, cost limits, and step caps load from compact YAML configs without editing Python code.
* **Trajectory JSON output:** Writes flat step-by-step transcripts suitable for automated grading and RL/SFT distillation pipelines.
* **Supply-chain note:** Default routing commonly references `LiteLLM`, which carries flagged 2026 supply-chain compromise risk in Sharbh's landscape matrix.

---

## Architecture

```mermaid
flowchart LR
  Task["Task DAG Node / Benchmark Run"] --> Mode["srx-agent Minimal Bash Mode (under 40 MB RSS)"]
  Mode --> Grammar["llguidance CFG / Native Tool Schema"]
  Grammar --> SB["srx-sandbox (Landlock / bwrap / Seatbelt / microVM)"]
  SB --> PTY["Optional Persistent srx-pty Turn"]
  PTY --> Scrub["Taint-Scrubbed JSONL Export (No Holdout / PII)"]
```

* Offering minimal linear bash mode natively inside `srx-agent` keeps `SWE-bench`-style eval speed while dropping Python, `LiteLLM`, and regex fence parsing.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `10,702` GitHub stars, release `v3.1.0`, pushed `2026-12-18`, SPDX license `MIT` (`SWE-agent/mini-swe-agent`).
* **Public benchmark claim:** Official `SWE-bench Verified` harness reports >74–76% resolution with frontier models on the bash-only loop.
* **Benchmark note:** Sharbh contains no local `SWE-bench` comparison measuring grammar-constrained `srx-agent` minimal mode versus regex-parsed Python `mini-swe-agent`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Stateless shell resets:** Independent `subprocess.run` invocations drop `cd` directories, exported environment variables, and active virtualenvs between turns.
* **Fragile fence extraction:** Parsing commands via regex from triple-backtick blocks fails more frequently than schema-constrained JSON or grammar-guided decoding.
* **Python + `LiteLLM` exposure:** Pulls Python (`>=3.10`) and `LiteLLM` (flagged 2026 supply-chain risk), lacking native AST/LSP tools, worktree DAGs, or `Cedar` policies.
* **Linear-history context bloat:** Verbose stdout/stderr piles up inside flat transcripts without compaction, `CAS` slicing, or cache-safe summarization.
* **Unredacted trajectory leaks:** Raw exported transcripts can capture secrets, PII, or holdout assertions unless scrubbed before distillation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves a lean ~100-line bash loop reaches top `SWE-bench Verified` scores with minimal scaffolding bias.
* Flat linear histories make checkpointing, debugging, and replay straightforward.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust minimal mode:** Ships opt-in linear-history bash mode inside `srx-agent` (`<40 MB` idle worker RSS, zero Python/Node/`LiteLLM` exposure) for headless CI, evals, and local-model loops.
* **Grammar-constrained tool emission:** Replaces triple-backtick regex extraction with native JSON tool-calling or `llguidance` CFG/FSM masks, plus optional persistent PTY turns through `srx-pty`.
* **Built-in OS isolation and taint scrubbing:** Runs every shell turn inside `srx-sandbox` and exports trajectories through a scrubbed JSONL pipeline dropping `holdout_derived`, `secret_detected`, and `pii_detected` entries.
* **Seamless DAG escalation:** Lets operators upgrade any minimal node to full LSP/SCIP/`ast-grep-core` editing and `srx-oracle` blind holdouts inside the same `Task DAG IR`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python + unpinned `uvx`/`LiteLLM` supply-chain stack in core eval or headless loops.
* No brittle Markdown fence regex parsing or uncompacted transcripts overflowing small local contexts.
* No unconfined host subprocesses bypassing `Cedar` rules or egress proxies.

---

## Primary Sources

* [SWE-agent/mini-swe-agent GitHub repository](https://github.com/SWE-agent/mini-swe-agent)
* [mini-swe-agent official documentation](https://mini-swe-agent.com/)
* [SWE-bench Verified leaderboards](https://www.swebench.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 17.2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
