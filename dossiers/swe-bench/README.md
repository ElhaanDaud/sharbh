# SWE-bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [SWE-bench/SWE-bench](https://github.com/SWE-bench/SWE-bench) *(transferred from `princeton-nlp/SWE-bench`; `swebench.com`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python 3.8+** containerized evaluation harness (`swebench/`, `tests/`, `pyproject.toml`, `uv.lock`, Docker & Modal runners)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SWE-bench** (`SWE-bench/SWE-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-bench/SWE-bench` | SPDX `MIT` | release `v5.0.1` | stars `6,354` | pushed `2026-09-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `swebench` Python evaluation CLI plus companion cloud submission tool `sb-cli`. |
| **TUI** | None | Headless batch evaluation logs only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Evaluates external coding agents against repository issues and patch outputs. |
| **Web** | Partial | Public leaderboard and documentation portal at `swebench.com` (`swebench.com/multimodal`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Containerized grading harness:** Uses Docker images per benchmark instance (introduced Jun 2024) for reproducible pass/fail test execution.
* **Cloud runners:** Supports Modal cloud evaluation (Jan 2025) and `swe-bench/sb-cli` for leaderboard submissions.
* **Benchmark variants:** Houses core SWE-bench, **SWE-bench Verified** (500 human-confirmed solvable issues, Aug 2024), and **SWE-bench Multimodal v2** (480 open-source visual tasks, Sep 2026).
* **Python tooling:** Uses `pyproject.toml`, `uv.lock`, `mkdocs.yml`, and `codecov.yml`.

---

## Core Concepts and Technical Mechanisms

* **Issue-to-patch task schema:** Supplies a repository commit, issue prompt, and test patch so `swebench` grades model diffs against real unit tests.
* **Harness module entry point:** Runs local container evaluations through `python -m swebench.harness.run_evaluation` with `--dataset_name`, `--split`, and `--run_id` flags.
* **Prediction log format:** Reads candidate patches from `--predictions_path` as `.jsonl` records, or evaluates reference fixes with the `gold` mode.
* **Parallel worker orchestration:** Scales container execution across `--max_workers` and narrows diagnostic runs to explicit tasks via `--instance_ids`.
* **Layered Docker image cache:** Isolates task environments per instance and tunes image reuse across `--cache_level` tiers (`none`, `base`, `env`, `instance`).
* **Cloud runner offloading:** Dispatches container workloads to `Modal` via `--modal` or submits predictions remotely through `sb-cli` (`swe-bench/sb-cli`).
* **Remote submission CLI:** Authenticates operators with `sb-cli gen-api-key` and `sb-cli verify-api-key`, then uploads runs through `sb-cli submit`.
* **Verified human-curated split:** Filters 500 solvable tasks in `SWE-bench/SWE-bench_Verified` that human engineers audited with OpenAI Preparedness.
* **Multimodal v2 visual evaluation:** Expands evaluation to 480 frontend tasks inside `SWE-bench/SWE-bench_Multimodal` on Hugging Face (`2026-09-01`).
* **Package and workspace layout:** Organizes harness logic in `swebench/`, test suites in `tests/`, docs in `docs/`, plus `pyproject.toml` and `uv.lock`.
* **Documentation and CI checks:** Builds localized documentation via `mkdocs.yml` and tracks test coverage through `codecov.yml`.

```mermaid
flowchart LR
    Task["GitHub Repo + Issue (Verified / Multimodal v2)"] --> Agent["Target Agent (srx-agent / External)"]
    Agent --> Patch["Candidate Unified Diff Patch"]
    Patch --> Dock["Docker / Modal Grading Harness (v5.0.1)"]
    Dock --> Score["Deterministic Pass/Fail Resolution Score"]
```

---

## Release Notes and Feature Evolution

* **`v5.0.1` (`pushed 2026-09-18`, `6,354` stars, `1,090` forks, `MIT`):** Builds on the [ICLR 2024 Oral SWE-bench paper](https://arxiv.org/abs/2310.06770) and the [ICLR 2025 SWE-bench Multimodal paper](https://arxiv.org/abs/2410.03859), adding Dockerized evaluation (`2024-06`), SWE-bench Verified (`2024-08`), Modal cloud evaluation and `sb-cli` (`2025-01`), and **SWE-bench Multimodal v2** (`480` open-source tasks, `2026-09-01`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Python package layout:** Core harness lives in `swebench/`, tests in `tests/`, docs in `docs/`, locked via `uv.lock` and `pyproject.toml`.
* **External datasets:** Loads benchmark splits including `SWE-bench/SWE-bench_Multimodal` from Hugging Face.
* **Documentation site:** Built via `mkdocs.yml` across English, Japanese, Simplified Chinese, and Traditional Chinese READMEs.

---

## Developer Workflow Analysis

1. **Select benchmark split:** Engineer picks SWE-bench Verified (500 tasks) or SWE-bench Multimodal v2 (480 visual tasks).
2. **Generate candidate patches:** Operator runs `srx-agent` (via CoW worktrees) over target issues and emits patch predictions.
3. **Grade inside containers:** Harness executes patches inside Docker (or Modal) to compute reproducible pass/fail test results.
4. **Track regressions over time:** Team compares pass rate, token cost, and wall-clock latency across Sharbh releases.

---

## Empirical Metrics and Benchmarks

* **Dataset scale (upstream README):** `500` tasks in SWE-bench Verified; `480` open-source tasks in SWE-bench Multimodal v2.
* **Sharbh baseline score:** `Unmeasured` inside Sharbh's harness (external `Interop` benchmark target).
* **GitHub traction:** `6,354` stars, `1,090` forks, and `94` open issues on `SWE-bench/SWE-bench` (`MIT`), tag `v5.0.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted generated patch execution:** Running LLM-generated patches requires strict Docker/VM isolation with outbound network disabled so tests cannot cheat or harm the host.
* **Benchmark contamination and overfitting:** Public GitHub issues risk training-data memorization; pair SWE-bench with private repo evals and `CVE-Bench` / `Harbor` suites.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Heavy Docker disk/CPU footprint for local full runs; Python/Docker prerequisite rather than a native Rust runner.

---

## Architectural Trade-offs and Limitations

* **External eval harness vs ADE runtime:** SWE-bench grades patch outcomes; it is never embedded inside `srx` or `srxd` production binaries.
* **Costly Docker matrix:** Running 500–480 containerized tests locally takes substantial disk and compute, motivating optional Modal or CI dispatch.
* **Single-metric blind spot:** Patch pass rate misses security hygiene, idle RSS, UX latency, and multi-agent merge quality.

---

## SWOT Analysis

* **Strengths:** Industry-standard open benchmark (`MIT`, `6,354` stars), reproducible Dockerized grading, human-verified 500-task subset, and 480-task Multimodal v2 expansion.
* **Weaknesses:** Heavy Docker storage/compute cost, potential pretraining contamination on public issues, and narrow single-patch scope.
* **Opportunities:** Gives Sharbh an objective external `Interop` benchmark to prove `srx-agent` accuracy, token efficiency, and visual-task performance across releases.
* **Threats:** Over-optimizing solely for public SWE-bench scores weakens real-world security, refactoring, and brownfield ADE ergonomics.

---

## Competitive Positioning and TCO

| Dimension | SWE-bench (`v5.0.1`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + Docker / Modal | External `Interop` eval target |
| Core purpose | Issue-to-patch benchmark grading | Target agent under test (`srx-agent`) |
| Key subsets | Verified (`500`), Multimodal v2 (`480`) | Paired with private + security evals |
| Isolation | Per-instance Docker container | CoW worktrees + `Landlock`/`Seatbelt` |
| Metrics tracked | Test pass/fail resolution rate | Pass rate + cost + RSS + latency |

* **Operational TCO:** Treating SWE-bench strictly as an external `Interop` CI benchmark tracks real coding quality without bloating Sharbh's runtime with Python or Docker.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Eval engineer:** Wants reproducible, containerized pass/fail grading on real GitHub issues across agent versions and models.
* **Platform operator:** Wants verified task counts and visual multimodal coverage without rebuilding benchmark datasets from scratch.
* **Research team:** Needs standard public baselines paired with anti-contamination checks and cost/latency telemetry.
* **Switching costs:** Low; SWE-bench consumes standard unified diff patches emitted by any agent harness.

---

## STRIDE Threat Model

| Category | Risk in SWE-bench (`v5.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Contaminated model recalls patch from training | Track private repo evals alongside public splits |
| **Tampering** | Patch modifies test suite files to force pass | Immutable grading tests inside isolated container |
| **Repudiation** | Unlogged runs hide model/prompt parameters | Record exact commit SHA and model inside `srx-audit.db` |
| **Information Disclosure** | Container mounts host secrets or `.ssh` | Zero host secret mounts during benchmark runs |
| **Denial of Service** | Infinite loops in generated patch hang Docker | Strict per-task CPU, RAM, and wall-clock timeouts |
| **Elevation of Privilege** | Container escape via privileged Docker flag | Run unprivileged containers with network disabled |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Docker disk fills during 500-task run | Incomplete eval batch | Medium | Disk watermark check | Prune instance images or run on remote Modal |
| Patch edits test harness to game score | Inflated false pass rate | High | Diff-path guard | Reject edits touching grading test files |
| Public dataset leakage inflates score | Misleading release metrics | High | Holdout comparison | Pair SWE-bench with private internal eval suites |
| Missing network block allows test cheating | Unreproducible pass | High | Container policy check | Disable outbound egress during grading |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets AI evaluation engineers, coding-agent builders, and model researchers grading `GitHub` issue-to-patch resolution on `SWE-bench Verified` and `Multimodal v2`. |
| **Positioning & Messaging** | Positions as the canonical `MIT` real-world patch benchmark (`v5.0.1`, `6,354` stars) backed by peer-reviewed ICLR 2024 and ICLR 2025 papers. |
| **Distribution & Acquisition Channels** | Distributes via `SWE-bench/SWE-bench` on `GitHub`, `Hugging Face` datasets (`SWE-bench_Multimodal`), `uv`/`pyproject.toml`, `sb-cli`, and `swebench.com` leaderboards. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT`; operators pay their own `Docker` host or `Modal` cloud runner compute bills (`Undisclosed` commercial monetization). |
| **Sales Motion & Adoption Loop** | Teams run `swebench` locally inside `Docker` or submit via `sb-cli` to `swebench.com`, then iterate on agent prompts and patches. |
| **Ecosystem, Partnerships & Moats** | Built with `OpenAI Preparedness` on the `500`-task `Verified` split; strong leaderboard network effects lock in unified-diff grading compatibility. |
| **Retention, Expansion & Risks** | Expands via `480`-task `Multimodal v2` frontend tasks; risks include heavy `Docker` disk footprint, public training-data leakage, and single-metric leaderboard bias. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `SWE-bench` (`v5.0.1`) strictly as an external `Interop` grading target that ingests unified diffs from `srx-agent` without adding `Python` or `Docker` to `srx`.
* **Zero-lock-in evaluation loop:** Generate candidate patches inside `srx-agent` CoW worktrees under `Landlock`/`Seatbelt` (`ADR-0007`), log commit SHA and model in `srx-audit.db`, and grade externally beside private holdout suites.
* **Clear runtime boundary:** Report `SWE-bench` resolution beside token cost, wall-clock latency, idle RSS, and security metrics. Keep benchmark scores external to the IDE runtime.

---

## How Sharbh Surpasses or Uses This

### What Makes SWE-bench Effective Today

* Established the canonical open-source (`MIT`, `6,354` stars, `v5.0.1`) issue-resolution benchmark grounded in the [ICLR 2024 SWE-bench paper](https://arxiv.org/abs/2310.06770) and the [ICLR 2025 SWE-bench Multimodal paper](https://arxiv.org/abs/2410.03859), complete with Dockerized grading, Verified (`500`), and Multimodal v2 (`480`).

### How Sharbh Outperforms or Uses It

* **Clean external `Interop` target:** Emits standard unified diffs from `srx-agent` into SWE-bench Docker/Modal harnesses with zero Python or Docker added to `srx` runtime.
* **Broader evaluation scorecard:** Reports SWE-bench resolution alongside token cost, wall-clock latency, idle RSS, security findings, and private-repo holdout suites.
* **Tamper-resistant execution:** Runs patch generation inside CoW worktrees with `Landlock`/`Seatbelt` and zero host secret mounts (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-number leaderboard fixation ignoring cost, latency, RSS, and security posture.
* Un-isolated or secret-bearing containers executing untrusted LLM-generated patches.
* Heavy Python and Docker dependencies bundled into the primary developer IDE runtime.

---

## Primary Sources

* [SWE-bench/SWE-bench Repository (MIT)](https://github.com/SWE-bench/SWE-bench)
* [SWE-bench Official Site (swebench.com)](https://www.swebench.com)
* [ICLR 2024 Oral: SWE-bench Paper](https://arxiv.org/abs/2310.06770)
* [ICLR 2025: SWE-bench Multimodal Paper](https://arxiv.org/abs/2410.03859)

---

## Cross-References

* [Agentless Dossier](../agentless/README.md)
* [AutoCodeRover Dossier](../auto-code-rover/README.md)
* [Harbor / Terminal-Bench Dossier](../harbor-terminal-bench/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
