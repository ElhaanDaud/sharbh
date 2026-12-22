# SWE-agent / `mini-swe-agent`

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [SWE-agent/mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent)
* **Access & License:** Open-source, **MIT** (original monolithic `SWE-agent` in maintenance mode; superseded by `mini-swe-agent`)
* **Language / Stack:** Python (`>=3.10`, distributed via PyPI / `uv` / `uvx`), stateless `subprocess.run` bash loop, `LiteLLM` / `OpenRouter` / custom routing, Docker / Podman / Singularity / `bubblewrap` / Modal sandboxes
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **SWE-agent / `mini-swe-agent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-agent/mini-swe-agent` | SPDX `MIT` | release `v3.1.0` | stars `10,729` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v3.1.0` (`pushed 2026-12-18`, `10,702` stars, `MIT`):** Replaces the heavier monolithic `SWE-agent` with ~100 lines of Python (`>=3.10`), stateless `subprocess.run` bash loops, YAML config templates, pluggable Docker/Podman/Singularity/`bubblewrap`/Modal hooks, and flat trajectory logs powering >74–76% `SWE-bench Verified` baselines.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Config Option | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI entrypoints** | `mini`, `mini-extra` (PyPI / `uvx`) | Interactive or batch benchmark loop | `srx-agent` minimal bash mode |
| **Sandbox backend** | `subprocess.run`, Docker, Podman, `bwrap`, Modal | Swaps command execution hook via YAML | Default-deny `srx-sandbox` |
| **YAML templates** | Prompt, model ID, cost limit, step cap | Runs reproducible sweeps without code edits | Typed `Task DAG IR` nodes |
| **Command extraction** | Triple-backtick regex fence parser | Pulls shell command from LLM text | `llguidance` CFG / JSON schema |
| **Trajectory export** | Flat JSONL step transcript | Feeds grading, RL, and SFT pipelines | Taint-scrubbed JSONL export |

---

## Developer Workflow Analysis

1. **Select YAML profile:** Operator defines prompt template, model ID, cost ceiling, step cap, and sandbox hook (`bwrap`, Docker, or Modal).
2. **Execute bash loop:** Agent emits one shell command per turn; harness runs stateless `subprocess.run` and appends stdout/stderr flat.
3. **Checkpoint and inspect:** Flat JSONL history supports direct replay and leaderboard scoring without complex state deserialization.
4. **Upgrade inside Sharbh:** Operators run minimal mode in pure Rust (`srx-agent`), then escalate directly to LSP/SCIP tools and `srx-oracle`.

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

## SWOT Analysis

* **Strengths**
  * Minimal ~100-line Python bash loop hits >74–76% `SWE-bench Verified` scores (`v3.1.0`, `10,702` stars).
  * Flat linear transcript simplifies checkpoint replay, debugging, and RL/SFT dataset export.
  * Clean single-hook sandbox swap across Docker, Podman, Singularity, `bubblewrap`, and Modal.
* **Weaknesses**
  * Stateless `subprocess.run` resets `cd`, env vars, and virtualenvs between every turn.
  * Triple-backtick regex fence parsing fails more often than grammar-constrained JSON tool calls.
  * Pulls Python (`>=3.10`) plus `LiteLLM`, which carries flagged 2026 supply-chain risk.
* **Opportunities**
  * Sharbh offers native pure-Rust minimal bash mode (`<40 MB` RSS) inside `srx-agent`.
  * Pairs `llguidance` CFG masks, optional `srx-pty` persistence, and taint-scrubbed JSONL exports.
* **Threats**
  * Unredacted trajectory exports leak secrets, PII, or holdout assertions into training sets.
  * Uncompacted stdout/stderr swells flat transcripts until small local context windows overflow.

---

## STRIDE Threat Model

| Category | Threat in `mini-swe-agent` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Floating `uvx` or compromised `LiteLLM` package | Malicious routing or code exec in CI | Pure-Rust `srx-agent`; zero Python/`LiteLLM` (`ADR-0007`) |
| **Tampering** | Regex misparses triple-backtick command block | Broken or unintended shell command runs | `llguidance` CFG / native JSON tool schemas |
| **Repudiation** | Exported JSONL drops holdout taint metadata | Contaminated eval or distillation dataset | Taint-scrubbed JSONL + `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | Raw transcript captures API key, PII, or holdout | Secrets leak into shared eval logs | Drop `secret_detected`/`pii_detected`/`holdout_derived` |
| **Denial of Service** | Verbose test output floods linear transcript | Context window overflows mid-run | `CAS` compaction + `read_cas_span` recovery |
| **Elevation of Privilege** | Default local `subprocess.run` runs unconfined | Host filesystem or secret compromise | Default-deny `srx-sandbox` (`ADR-0007`, `ADR-0008`) |

---

## Competitive Positioning and TCO

| Dimension | `mini-swe-agent` (`v3.1.0`) | Sharbh (`srx-agent` Minimal Mode) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` (Python + `LiteLLM` deps) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free harness; uncompacted token burn | Free native; `CAS` cuts token spend | Lower eval cost |
| **Idle RSS / Footprint** | Python `>=3.10` + `LiteLLM` (`Unmeasured`) | Pure-Rust `srx-agent` worker | `<40 MB` idle RSS |
| **Offline / Air-Gap** | Needs local weights + `bwrap`/Docker | Offline `srx-sandbox` + local models | `AirgapLocal` default |
| **Tool Parsing** | Markdown triple-backtick regex | Native JSON / `llguidance` CFG | Zero parse drift |
| **Shell Continuity** | Stateless `subprocess.run` reset | Optional persistent `srx-pty` turns | Stateful when needed |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Eval researcher:** Benchmarks raw model skill with minimal scaffolding; switching to `srx-agent` minimal mode preserves flat replay with zero Python friction.
* **Security team:** Removes flagged `LiteLLM` and unpinned `uvx` deps; migration to pure-Rust `srx-agent` eliminates supply-chain lock-in.
* **RL/SFT data engineer:** Exports clean trajectories for distillation; moving to Sharbh's taint-scrubbed JSONL cuts manual PII/holdout redaction friction.
* **Local-model operator:** Runs tight bash loops in small context windows; `CAS` compaction cuts overflow rework friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **`LiteLLM` supply-chain risk** | Default router pulls flagged 2026 package | Compromised eval host or leaked keys | Critical | Zero Python/`LiteLLM` in `srx-agent` core |
| **Holdout/PII dataset leak** | Raw JSONL exports unredacted transcripts | Contaminated eval or leaked secrets | Critical | Mandatory scrub dropping tainted entries |
| **Regex fence misparse** | Nested backticks break command extractor | Wrong or truncated shell string runs | Medium | `llguidance` CFG / typed JSON tool schema |
| **Stateless env loss** | `subprocess.run` resets `cwd` and venv | Agent wastes turns re-exporting env | Low | Optional persistent `srx-pty` (`ADR-0005`) |
| **Transcript context overflow** | Verbose stdout stays verbatim in history | Agent loses task instructions | Medium | `CAS` span folding + `read_cas_span` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Eval researchers, RL/SFT distillation engineers, and headless CI operators who benchmark frontier models on `SWE-bench Verified`. |
| **Positioning & Messaging** | Minimalist ~100-line Python bash-only agent (`SWE-agent/mini-swe-agent`, `v3.1.0`) that scores >74%–76% on `SWE-bench Verified` without custom ACI scaffolding. |
| **Distribution & Acquisition Channels** | GitHub (`10,729` stars), PyPI (`mini`, `mini-extra`), `uv`/`uvx`, `mini-swe-agent.com`, and official `SWE-bench` leaderboard baselines (`swebench.com`). |
| **Pricing, Packaging & Monetization** | Free `MIT` Python harness (`$0`). Users pay separate LLM API or `Modal` cloud sandbox compute bills (`Undisclosed` aggregate spend). |
| **Sales Motion & Adoption Loop** | Zero-friction `uvx` install with YAML config templates, single-hook swap to `bwrap`/Docker/Modal, and flat JSONL trajectory export for SFT/RL. |
| **Ecosystem, Partnerships & Moats** | Official `SWE-bench` lineage after monolithic `SWE-agent` (`SWEEnv`/`SWE-ReX`), clean flat replay logs, and broad research citation gravity. |
| **Retention, Expansion & Risks** | Default `LiteLLM` 2026 supply-chain risk, stateless `subprocess.run` env resets, brittle regex fence parsing, and unredacted holdout/PII leaks threaten production use. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target security-conscious eval teams and CI operators who want to remove `LiteLLM` exposure, floating `uvx` installs, or unredacted JSONL leaks.
* **Migration and proof-of-value:** Switch YAML eval profiles to `srx-agent` pure-Rust minimal bash mode (`<40 MB` idle RSS) with `llguidance` CFG tool schemas. Pair optional `srx-pty` (`ADR-0005`), `srx-sandbox` (`ADR-0007`, `ADR-0008`), `CAS` span folding, and taint-scrubbed JSONL (`specs/kernel.md`).
* **Counter-messaging:** Deliver apples-to-apples bash eval speed in `MIT` Rust while you drop Python/`LiteLLM` dependencies and escalate directly into `Task DAG IR` + `srx-oracle`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves a lean ~100-line bash loop reaches top `SWE-bench Verified` scores with minimal scaffolding bias.
* Flat linear histories make checkpointing, debugging, and replay straightforward.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust minimal mode:** Ships opt-in linear-history bash mode inside `srx-agent` (`<40 MB` idle worker RSS, zero Python/Node/`LiteLLM` exposure) for headless CI, evals, and local-model loops.
* **Grammar-constrained tool emission:** Replaces triple-backtick regex extraction with native JSON tool-calling or `llguidance` CFG/FSM masks, plus optional persistent PTY turns through `srx-pty`.
* **Built-in OS isolation and taint scrubbing:** Runs every shell turn inside `srx-sandbox` and exports trajectories through a scrubbed JSONL pipeline dropping `holdout_derived`, `secret_detected`, and `pii_detected` entries.
* **Direct DAG escalation:** Lets operators upgrade any minimal node to full LSP/SCIP/`ast-grep-core` editing and `srx-oracle` blind holdouts inside the same `Task DAG IR`.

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

* [ADR-0005: Virtual Terminal Engine](../../adr/0005-vt.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADR-0008: MicroVM Sandbox Tier](../../adr/0008-microvm.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 17.2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
