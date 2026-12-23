# Agentless

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [OpenAutoCoder/Agentless](https://github.com/OpenAutoCoder/Agentless) | [Paper (arXiv:2407.01489)](https://arxiv.org/abs/2407.01489)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** (three-phase deterministic pipeline scripts, SWE-bench Docker harness)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Agentless** (`OpenAutoCoder/Agentless`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenAutoCoder/Agentless` | SPDX `MIT` | release `v1.5.0` | stars `2,143` | pushed `2024-12-22` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Executes phase scripts for localization, repair sampling, and patch validation. |
| **TUI** | None | Batch research script suite with no interactive terminal UI. |
| **Desktop GUI** | None | No desktop editor or ADE shell. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Credential var:** Reads `OPENAI_API_KEY` from the shell environment (with later README updates adding Claude 3.5 Sonnet support).
* **Filtered benchmark subset:** Ships `classification/` containing manual SWE-bench Lite classifications and filtered `SWE-bench-lite-S` entries.
* **Preprocessed artifact:** Publishes `swebench_repo_structure` to avoid recomputing repository trees on repeated runs.

---

## Core Concepts and Technical Mechanisms

* **Non-agentic three-phase pipeline:** Agentless replaces open-ended autonomous loops with fixed, inspectable stages for localization, repair, and patch validation ([arXiv:2407.01489](https://arxiv.org/abs/2407.01489)).
* **Repository skeleton extraction (`get_repo_structure/`):** Scripts in `agentless/get_repo_structure/` and `get_repo_structure.py` parse target repositories into JSON file, class, and function trees.
* **Preprocessed structure cache:** Operators export `PROJECT_FILE_LOC` to reuse serialized `swebench_repo_structure` and `swebench_lite_repo_structure.zip` trees across benchmark runs.
* **Hierarchical fault localization (`agentless/fl/`):** The `localize.py` and `FL.py` modules narrow candidates from files to classes or functions and then to exact line intervals.
* **Threaded file-level CLI pass:** Flag `--file_level` pairs with `--output_folder`, `--num_threads`, and `--skip_existing` to write ranked locations into `loc_outputs.jsonl`.
* **Focused multi-sample repair (`agentless/repair/`):** Script `repair.py` reads `--loc_file` and generates candidate patches only inside localized windows rather than across full repositories.
* **Context-bounded diff generation:** Repair runs pass `--loc_interval`, `--top_n`, `--context_window`, `--max_samples`, `--cot`, `--diff_format`, and `--gen_and_process` to constrain patch scope.
* **Test-backed patch reranking (`rerank.py`):** Validation filters candidate diffs with reproduction and regression tests before `rerank.py` applies majority voting across surviving patches.
* **Filtered benchmark artifacts (`classification/`):** The `classification/` directory stores manual `SWE-bench` Lite classifications alongside filtered `SWE-bench-lite-S` problem subsets.
* **Flat Python environment setup:** Dependency file `requirements.txt` and environment variable `OPENAI_API_KEY` drive batch execution across `agentless_swebench_lite` and `agentless_swebench_verified` outputs.
* **Deterministic cost-efficiency baseline:** Release `v1.5.0` proves structured staged routing matches autonomous loops on `SWE-bench` solve rates at much lower token cost.

```mermaid
flowchart LR
    Issue["Issue + Repo Structure Tree"] --> Loc["Phase 1: Hierarchical Localization (File to Symbol to Lines)"]
    Loc --> Rep["Phase 2: Multi-Sample Candidate Repair"]
    Rep --> Val["Phase 3: Reproduction + Regression Tests + Voting"]
    Val --> Patch["Selected Verified Patch"]
```

---

## Release Notes and Feature Evolution

* **`v1.5.0` (`2024-10-29`, pushed `2024-12-22`, `2,143` stars, `241` forks, `MIT`):** Released `Agentless 1.5` after `v1.0` (`2024-07-01`, `27.3%` / `82` fixes on SWE-bench Lite at `$0.34`/issue average). In December 2024, integration with Claude 3.5 Sonnet reached `40.7%` on SWE-bench Lite and `50.8%` on SWE-bench Verified.

---

## Application Settings, Keybindings, and Configuration Schema

* **Dependency setup:** Uses flat `requirements.txt` and `pre-commit` hooks rather than a packaged daemon or TOML config file.
* **Artifact caching:** Consumes serialized `swebench_repo_structure` JSON trees and saves run outputs (`agentless_swebench_lite`, `agentless_swebench_verified`).
* **Authentication:** Relies on exported environment variables (`OPENAI_API_KEY`).

---

## Developer Workflow Analysis

1. **Install dependencies:** Researcher runs `pip install -r requirements.txt` and exports `OPENAI_API_KEY`.
2. **Precompute repo structure:** Pipeline parses file trees and symbol skeletons (`get_repo_structure/`).
3. **Run localization:** Phase 1 narrows the issue from files to classes/functions to fine-grained edit lines.
4. **Sample candidate patches:** Phase 2 generates multiple candidate diffs at localized sites.
5. **Validate and vote:** Phase 3 filters patches via reproduction and regression tests, selecting the top candidate.

---

## Empirical Metrics and Benchmarks

* **Reported SWE-bench Lite (`v1.0`, `2024-07-01`):** `27.3%` (`82` fixes) at `$0.34` average cost per issue.
* **Reported Claude 3.5 Sonnet run (`2024-12-02`):** `40.7%` on SWE-bench Lite and `50.8%` on SWE-bench Verified.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (batch Python scripts).
* **GitHub traction:** `2,143` stars and `241` forks on `OpenAutoCoder/Agentless` (`MIT`), release `v1.5.0`.

---

## Security Posture, CVEs, and User Pain Points

* **No active maintenance since `2024-12-22`:** Stale research snapshot lacks modern `MCP`, `ACP`, and sandbox integrations.
* **Plaintext env-var secrets:** Reads API keys directly from shell environment variables.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Rigid SWE-bench script structure requires manual adaptation for arbitrary live repositories and interactive edits.

---

## Architectural Trade-offs and Limitations

* **No iterative feedback on wrong localization:** A missed file in Phase 1 blocks Phase 2 repair unless operators fall back to a second loop.
* **Benchmark-specific scripts:** Tailored to offline Python/Docker SWE-bench evaluations rather than real multi-language monorepos.
* **Zero interactive UX:** Offers no terminal UI, code editor, worktree isolation, or live diff review.

---

## SWOT Analysis

* **Strengths:** Seminal `MIT` demonstration that deterministic 3-phase pipelines beat chaotic loops on cost (`$0.34`/issue in `v1.0`), high signal-to-noise ratio (`40.7%` Lite / `50.8%` Verified with Sonnet 3.5), and simple reproducible design ([arXiv:2407.01489](https://arxiv.org/abs/2407.01489)).
* **Weaknesses:** Unmaintained since `2024-12-22`, rigid no-backtrack phases, Python-only SWE-bench scripts, and no interactive surface or sandbox.
* **Opportunities:** Directly informs Sharbh's deterministic staged routing, candidate patch tournament over CoW worktrees, and `Blind Oracle` verification (`ADR-0005`, `ADR-0008`).
* **Threats:** Pure fixed pipelines fail on exploratory refactors and ambiguous cross-repo architecture changes that require interactive tools.

---

## Competitive Positioning and TCO

| Dimension | Agentless (`v1.5.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Workflow model | Fixed 3-phase batch scripts | Hybrid staged router + bounded agent loop |
| Localization | Precomputed Python skeleton JSON | Live `Tree-sitter` + `SCIP` (`srx-index`) |
| Repair tournament | Single-repo sequential samples | Parallel CoW worktree candidates |
| Validation | Reproduction + regression + vote | `Refinery` CI gate + `Blind Oracle` |
| Maintenance state | Last pushed `2024-12-22` | Active pure-Rust `srx` platform |

* **Operational TCO:** Deterministic localization before repair slashes token burn dramatically compared to open-ended tool-calling loops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Budget-conscious engineering lead:** Wants predictable token cost per resolved bug instead of runaway autonomous agent loops.
* **Evaluation engineer:** Wants a crisp non-agentic baseline to prove whether complex agent loops add real solve-rate lift.
* **CI maintainer:** Wants reproduction-test + regression-test patch selection integrated directly into merge queues.
* **Switching costs:** Low; Sharbh embeds the three-phase discipline directly inside `srx-agent` and `Refinery`.

---

## STRIDE Threat Model

| Category | Risk in Agentless (`v1.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale dependencies lack supply-chain updates | Pinned Rust workspace + `cargo deny` |
| **Tampering** | Generated reproduction tests reward-hack validation | Sealed `Blind Oracle` verifier (`ADR-0008`) |
| **Repudiation** | Un-signed JSON patch logs | Immutable `srx-audit.db` wave lineage |
| **Information Disclosure** | Env-var API keys exposed during test runs | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded patch sampling multiplies API spend | Hard token and sample caps in `srxd` |
| **Elevation of Privilege** | Test scripts execute untrusted patches unsandboxed | `Landlock` / `Seatbelt` / microVM worktrees |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Phase 1 misses true buggy file | All Phase 2 patches fail | High | Regression test failure | Allow bounded re-localization fallback |
| Model writes weak reproduction test | False-positive patch selected | High | Sealed oracle mismatch | Run independent hidden/golden test suite |
| Majority vote picks wrong style | Suboptimal or fragile patch | Medium | Static analysis + review | Score patches by lint, tests, and diff size |
| Stale repo structure cache | Localization targets deleted files | Low | Git tree hash check | Keep live incremental `srx-index` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Evaluation engineers, research teams, and budget-focused engineering leads who run deterministic SWE-bench or Python issue-repair pipelines. |
| **Positioning & Messaging** | Frames non-agentic three-phase localization, repair, and test voting as cheaper (`$0.34`/issue in `v1.0`) than open-ended agent loops. |
| **Distribution & Acquisition Channels** | Spreads through [arXiv:2407.01489](https://arxiv.org/abs/2407.01489) academic citations and GitHub discovery (`2,143` stars, `241` forks on `OpenAutoCoder/Agentless`). |
| **Pricing, Packaging & Monetization** | Ships free `MIT` Python scripts (`v1.5.0`) with zero commercial tier; users pay only `OPENAI_API_KEY` or Claude API token fees. |
| **Sales Motion & Adoption Loop** | Zero-sales researcher motion: clone repository, run `pip install -r requirements.txt`, load `swebench_repo_structure`, and execute Docker phases. |
| **Ecosystem, Partnerships & Moats** | Anchors in SWE-bench Lite (`40.7%` Sonnet 3.5) and SWE-bench Verified (`50.8%`) leaderboards with `classification/` filtered subsets. |
| **Retention, Expansion & Risks** | No active pushes since `2024-12-22`, Python-only Docker coupling, no interactive UI, and no recovery path after wrong Phase 1 localization. |

### Sharbh Counter-GTM Playbook

* Displace stale `2024-12-22` batch Python scripts when teams move from offline SWE-bench benchmarks into live multi-language repositories.
* Move users onto `srx-index` (`Tree-sitter` + `SCIP`) and `srx-agent` with parallel CoW worktrees, bounded fallback, and `Blind Oracle` checks in `Refinery` (`ADR-0005`, `ADR-0008`).
* Message Sharbh as the active `MIT` pure-Rust evolution of three-phase cost discipline with `ByoProxyInjected` key isolation and `srx-audit.db` wave lineage (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes Agentless Effective Today

* Proves that cheap, deterministic localization (`file -> symbol -> lines`), focused multi-sample repair, and test-backed validation can rival open-ended agent loops (`$0.34`/issue `v1.0`; `50.8%` Verified with Sonnet 3.5).
* Provides a clean, `MIT`-licensed mental model for bounding LLM autonomy and cost.

### How Sharbh Outperforms or Uses It

* **Hybrid staged pipeline + bounded fallback:** Uses `srx-index` (`Tree-sitter` + `SCIP`) for Phase 1 localization before launching focused repair candidates in parallel CoW worktrees, falling back to interactive loops only when localization fails (`ADR-0005`).
* **Sealed `Blind Oracle` validation:** Replaces self-generated reproduction tests with isolated deterministic gates and cold review inside `Refinery` (`ADR-0008`).
* **Active pure-Rust runtime:** Ships zero Python script drift, OS-keyring secret isolation, and `Landlock`/`Seatbelt` sandboxing under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Rigid no-backtrack batch pipelines that cannot recover from a missed localization step.
* Offline SWE-bench script coupling with no live IDE, worktree, or CI integration.
* Self-authored reproduction tests without an independent verifier boundary.

---

## Primary Sources

* [OpenAutoCoder/Agentless Repository (MIT)](https://github.com/OpenAutoCoder/Agentless)
* [Agentless Paper (arXiv:2407.01489)](https://arxiv.org/abs/2407.01489)
* [OpenAutoCoder/Agentless Releases](https://github.com/OpenAutoCoder/Agentless/releases)

---

## Cross-References

* [AutoCodeRover Dossier](../auto-code-rover/README.md)
* [Mini-SWE-Agent Dossier](../mini-swe-agent/README.md)
* [Trae Agent Dossier](../trae-agent/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
