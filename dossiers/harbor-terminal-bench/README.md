# Harbor & Terminal-Bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [harbor-framework/harbor](https://github.com/harbor-framework/harbor)
* **Access & License:** Open-source — `Harbor` **Apache-2.0**; `Terminal-Bench` **MIT / Apache**
* **Language / Stack:** Python CLI (`uv tool install harbor`) + containerized sandbox orchestration (`Docker`, `Modal`, `Daytona`, `GKE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor / Terminal-Bench** (`harbor-framework/harbor`, `harbor-framework/terminal-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `harbor-framework/harbor` | SPDX `Apache-2.0` | release `v0.30.0` | stars `8,233` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Harbor (`v0.30.0`) is the `Apache-2.0` evaluation and rollout framework built by the creators of `Terminal-Bench`. Where `Terminal-Bench` supplies realistic multi-step terminal and systems-engineering tasks, Harbor orchestrates arbitrary coding agents across parallel local or cloud sandboxes and grades post-execution machine state deterministically.

* **State-based deterministic grading:** Evaluates final container filesystem, process, and service state via task verifier suites after the agent exits—avoiding brittle string matching or multiple-choice proxies.
* **Realistic systems tasks (`Terminal-Bench`):** Covers software engineering, ML pipelines, networking, debugging legacy builds, and systems administration inside sandboxed OS environments.
* **Multi-benchmark portability:** Runs `Terminal-Bench`, `SWE-bench`, `Aider Polyglot`, and custom task datasets through one consistent harness interface.
* **Agent-agnostic scaffold runner:** Executes any containerized coding agent including `Claude Code`, `OpenHands`, `Codex CLI`, `mini-swe-agent`, or Sharbh's `srx` CLI.
* **Horizontal cloud sandboxing:** Abstracts environment backends across local `Docker` and cloud providers (`Modal`, `Daytona`, `GKE`) to run hundreds or thousands of tasks concurrently (`--n-concurrent`).
* **RL / SFT rollout interface:** Exposes structured agent trajectory rollouts supporting reinforcement learning, supervised fine-tuning, and prompt optimization beyond static scoring.
* **Trace and artifact capture:** Archives per-task shell histories, agent transcripts, verifier outputs, and failure logs for reproducible debugging.
* **CLI-first `uv` workflow:** Installs via `uv tool install harbor` and launches sweeps with declarative flags (`--dataset`, `--agent`, `--model`, `--n-concurrent`, `--env`).
* **Mandatory isolation:** Gives root-level task shells safely inside disposable containers so destructive commands never touch host developer machines.
* **Anti-vibe-check regression gate:** Enables quantitative before/after scoring whenever agent scaffolds, compaction logic, or local model routers change.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `harbor run` CLI orchestrates datasets, agents, concurrency, sandbox backends, and report output. |
| TUI | Partial | Live terminal progress bars and per-task status summaries during parallel sweeps. |
| Desktop GUI | None | No native desktop app. |
| IDE | None | External CI/eval infrastructure; no IDE extension. |
| Web | Partial | External public leaderboards (`tbench.ai`); harness runs locally or in cloud CI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Primary run invocation:** `uv run harbor run --dataset terminal-bench@latest --agent <name> --model <provider/model> --n-concurrent 50 --env modal` drives cloud-parallel benchmarks.
* **Sandbox backend swap:** `--env` switches cleanly between local `Docker` and managed cloud sandboxes (`Modal`, `Daytona`, `GKE`) without rewriting task definitions.
* **Credential passthrough:** Reads provider keys (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, and sandbox tokens) from host env vars injected narrowly into agent runners.
* **Custom agent adapters:** New agent harnesses plug in via thin container scripts implementing Harbor's setup, run, and trace-collection hooks.

---

## Architecture

```mermaid
flowchart LR
  CLI["harbor run (Python / uv, v0.30.0)"] --> DS["Dataset (Terminal-Bench / SWE-bench / Polyglot)"]
  CLI --> Env["Sandbox Provider (Docker / Modal / Daytona / GKE)"]
  Env --> Box["Disposable Task Containers (N Concurrent)"]
  Box --> Agent["Agent Under Test (Claude Code / OpenHands / srx)"]
  Agent --> State["Post-Execution OS State"]
  State --> Verifier["Deterministic Task Verifier Suite"]
  Verifier --> Logs["Traces + Scores + Rollout Artifacts"]
```

* Decoupling task definitions, sandbox providers, and agent adapters lets CI benchmark `srx-agent` fairly against external baselines using identical container state verifiers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `8,233` GitHub stars, release `v0.30.0`, pushed `2026-12-20`, license `Apache-2.0`.
* **Concurrency design:** Local sequential `Docker` sweeps bottleneck quickly; cloud backends (`Modal`/`Daytona`/`GKE`) scale parallel grids horizontally.
* **Benchmark note:** Sharbh has not yet committed a baseline `harbor run` score table for `srx-agent` inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy offline CI infrastructure:** Python orchestration plus container grids belong in CI/eval jobs, never inside interactive desktop ADE binaries.
* **Cloud sandbox and token cost:** Running hundreds of concurrent Frontier-model tasks across cloud sandboxes accrues significant LLM API and compute charges.
* **Container root security boundary:** Evaluating untrusted agent trajectories requires strict network egress controls and ephemeral sandboxes so tasks cannot exfiltrate credentials or cheat via internet lookups.
* **Flaky environment drift:** External package downloads inside task Dockerfiles cause non-reproducible build failures over time unless mirrored or pinned hermetically.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Objective, state-based systems benchmark replacing subjective "vibe checks" for terminal and coding agents.
* Clean sandbox abstraction scales the same task suite from local `Docker` to thousands of parallel cloud containers.
* Reusable rollout interface supports evals, SFT, and RL workflows across heterogeneous agent harnesses.

### How Sharbh Outperforms or Uses It
* **Primary external CI benchmark suite (`Interop`):** Wired strictly into Sharbh CI (outside release archives, Section 17.2) to measure `srx-agent`, `srx-pty`, and local `mistral.rs` / `llama-server` routing regressions quantitatively.
* **Zero runtime footprint:** Python, `Docker`, and cloud sandbox SDKs never enter Sharbh's desktop or CLI binary graphs.
* **Hermetic task hygiene:** Pairs Harbor runs with strict egress allowlists and pinned snapshots so benchmark improvements reflect genuine agent capability rather than external network drift.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python or `Docker` benchmark orchestration bundled inside Sharbh desktop/CLI releases.
* No reliance on subjective manual evals when tuning core agent loops or routers.
* No unpinned task containers breaking reproducibility silently across CI runs.

---

## Primary Sources

* [harbor-framework/harbor GitHub repository](https://github.com/harbor-framework/harbor)
* [Harbor framework official site](https://harborframework.com/)
* [Terminal-Bench official site](https://www.tbench.ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
