# Harbor & Terminal-Bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [harbor-framework/harbor](https://github.com/harbor-framework/harbor)
* **Access & License:** Open-source — `Harbor` **Apache-2.0**; `Terminal-Bench` **MIT / Apache**
* **Language / Stack:** Python CLI (`uv tool install harbor`) + containerized sandbox orchestration (`Docker`, `Modal`, `Daytona`, `GKE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor / Terminal-Bench** (`harbor-framework/harbor`, `harbor-framework/terminal-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `harbor-framework/harbor` | SPDX `Apache-2.0` | release `v0.30.0` | stars `8,275` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v0.30.0`, pushed `2026-12-20`):** Upstream maintains `8,233` GitHub stars under `Apache-2.0` (`Terminal-Bench` `MIT`/`Apache`).
* **State-based deterministic grading:** Evaluates final container filesystem, process, and service state after agent exit rather than brittle string matching.
* **Multi-benchmark portability:** Supports `Terminal-Bench`, `SWE-bench`, `Aider Polyglot`, and custom datasets through one harness CLI.
* **Horizontal cloud sandboxing:** Abstracts local `Docker` alongside `Modal`, `Daytona`, and `GKE` via `--env` and `--n-concurrent`.
* **RL / SFT rollout artifacts:** Captures shell histories, agent transcripts, verifier outputs, and failure logs supporting evals and post-training sweeps.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `uv tool install harbor` | Setup | Installs Python CLI harness outside project dependencies. | CI/eval environments only; zero Python inside Sharbh binaries. |
| `--dataset` | Task suite | Selects `terminal-bench@latest`, `SWE-bench`, or custom suites. | Runs pinned snapshots in CI to prevent drift regressions. |
| `--agent` / `--model` | Target | Plugs containerized `Claude Code`, `OpenHands`, `Codex`, or `srx`. | Benchmarks `srx-agent` fairly against external baselines. |
| `--env` (`docker`/`modal`/`daytona`/`gke`) | Sandbox | Switches local vs. cloud parallel container execution grids. | Keeps root-level task shells isolated from developer hosts. |
| `--n-concurrent` | Scale | Controls parallel task container fan-out across cloud providers. | Tuned to CI budget and egress controls. |

---

## Developer Workflow Analysis

1. **Select dataset and backend:** The eval engineer configures `harbor run` with a pinned dataset, `--agent srx`, target model, and `--env` (`docker`/`modal`/`daytona`/`gke`).
2. **Execute isolated trajectories:** Harbor boots disposable root-isolated containers so agents perform real multi-step systems engineering tasks safely.
3. **Grade machine state:** Deterministic task verifiers inspect post-execution filesystem, process, and service state rather than self-reported answers.
4. **Gate regressions in CI:** Sharbh tracks quantitative before/after scores outside desktop release archives when tuning `srx-agent`, `srx-pty`, or `srx-llm` routers.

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

## SWOT Analysis

* **Strengths:** Objective state-based systems grading (`8,233` stars at `v0.30.0`), `Apache-2.0`, multi-benchmark portability, and scalable `Docker`/`Modal`/`Daytona`/`GKE` execution.
* **Weaknesses:** Heavy Python/container CI infrastructure, high cloud sandbox and frontier-model token cost, and non-reproducible unpinned task Dockerfiles.
* **Opportunities:** Provides Sharbh an unbiased external CI regression suite measuring `srx-agent` and local `srx-llm` routing changes quantitatively.
* **Threats:** Unrestricted container internet egress allows benchmark cheating or key exfiltration, and unpinned apt/pip installs cause flaky CI drift.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unpinned agent containers or modified verifiers skew leaderboard claims. | Pin dataset, container, and `srx` commit hashes in CI manifests. |
| Tampering | Agents inside task containers could inspect or alter grading logic. | Keep Harbor verifiers outside agent write paths post-execution. |
| Repudiation | Missing trajectory logs obscure why a benchmark score moved. | Archive per-task shell histories, transcripts, and verifier outputs. |
| Information Disclosure | Host env vars (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`) leak inside runners. | Inject narrow ephemeral tokens with strict egress allowlists. |
| Denial of Service | Large `--n-concurrent` grids exhaust cloud quota or CI runner RAM. | Cap concurrency and token budgets explicitly in CI workflows. |
| Elevation of Privilege | Root-level task shells run destructive commands on mis-scoped hosts. | Run strictly inside ephemeral disposable containers or microVMs. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Harbor (`v0.30.0`) | Ad-Hoc Vibe Checks | Sharbh CI Eval (`srx` + `Harbor`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (`T-Bench` `MIT`/`Apache`) | None | Core `MIT` (CI-only `Interop`) |
| Grading method | Deterministic OS state verifiers | Subjective manual review | Reproducible state-based CI gate |
| Local desktop footprint | Heavy Python + Docker grid | Zero | Zero (excluded from release binaries) |
| Parallel scale | `Docker` / `Modal` / `Daytona` / `GKE` | Sequential manual tests | Local smoke + cloud CI sweeps |
| Air-gap / offline mode | Offline with mirrored images | Offline | Offline with pinned local weights |
| Operating cost / TCO | High cloud + token cost at scale | High hidden regression cost | Targeted CI gates curb regressions |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agent harness engineer:** Needs objective pass/fail scores when refactoring compaction, tool loops, or local model routing.
* **CI maintainer:** Needs reproducible containerized grading that isolates destructive systems tasks from runner hosts.
* **ML researcher:** Needs structured shell trajectories and verifier artifacts for SFT/RL rollout analysis across agents.
* **Switching friction and migration:** Implementing Harbor's thin setup/run/trace adapter lets `srx` run beside external baselines with zero task rewrites.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Flaky CI drift | Unpinned external downloads in task Dockerfiles | Non-reproducible score swings | High | Mirror dependencies and pin dataset/container digests hermetically. |
| Benchmark cheating | Task container has unrestricted web egress | Inflated invalid pass rates | High | Enforce strict egress allowlists during CI benchmark sweeps. |
| Credential exfiltration | Broad provider keys exposed inside task shell | Stolen LLM or cloud tokens | Critical | Inject narrowly scoped ephemeral tokens outside agent access. |
| Unbounded eval bill | High `--n-concurrent` runs stuck agent loops | Large unexpected API/cloud spend | Medium | Set hard timeouts and token budgets on every CI job. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent harness engineers, CI maintainers, and ML post-training teams who run quantitative systems benchmarks and RL/SFT trajectory rollouts. |
| **Positioning & Messaging** | Frames `Harbor` (`v0.30.0`) and `Terminal-Bench` as deterministic post-execution OS state grading that replaces subjective "vibe checks". |
| **Distribution & Acquisition Channels** | GitHub (`harbor-framework/harbor`, `8,275` stars), `uv tool install harbor`, public `tbench.ai` leaderboards, and `harborframework.com` documentation. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` (`Harbor`) and `MIT`/`Apache` (`Terminal-Bench`) (`$0` software). Users pay frontier LLM tokens and `Docker`/`Modal`/`Daytona`/`GKE` compute (`Undisclosed` discounts). |
| **Sales Motion & Adoption Loop** | Teams start locally with `Docker` sweeps (`harbor run`), then scale `--n-concurrent` grids onto `Modal`, `Daytona`, or `GKE` for CI gates and RL rollouts. |
| **Ecosystem, Partnerships & Moats** | Multi-benchmark support (`Terminal-Bench`, `SWE-bench`, `Aider Polyglot`), thin adapters (`Claude Code`, `OpenHands`, `Codex CLI`, `srx`), and `tbench.ai` leaderboards anchor adoption. |
| **Retention, Expansion & Risks** | Reproducible trajectory archives drive CI lock-in. High token/cloud bills, unpinned Dockerfile drift, and container egress leaks risk budget overruns and invalid scores. |

### Sharbh Counter-GTM Playbook

* **Optional CI benchmark bridge:** Position `Harbor` and `Terminal-Bench` strictly as external `Interop` CI regression suites that grade `srx` CLI, `srx-agent`, `srx-pty`, and local `srx-llm` routers (`specs/verify.md`, `specs/kernel.md`).
* **Zero-lock-in hermetic path:** Implement Harbor's thin adapter so `srx` runs beside external harnesses in CI with pinned digests, strict egress allowlists, and ephemeral tokens (`ADR-0007`, `ADR-0008`).
* **Boundary counter-messaging:** Keep Python, `Docker`, and cloud sandbox SDKs completely outside `MIT` Sharbh desktop and CLI release binaries so user installs stay lean and offline-ready.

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
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [MicroVM ADR](../../adr/0008-microvm.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
