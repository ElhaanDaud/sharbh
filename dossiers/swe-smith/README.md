# SWE-smith (`SWE-bench/SWE-smith`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [SWE-bench/SWE-smith](https://github.com/SWE-bench/SWE-smith)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** + **Docker** (`RepoProfiles`, synthetic bug injection, automated test-harness filtering)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SWE-smith** (`SWE-bench/SWE-smith`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-bench/SWE-smith` | SPDX `MIT` | release `v0.0.6` | stars `852` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

SWE-smith (`SWE-bench/SWE-smith`, NeurIPS 2025 spotlight) is an automated "SWE-gym" pipeline that builds scalable Docker execution environments and synthesizes **50,000+ verifiable software-engineering tasks** by injecting bugs into real repositories and validating them against existing unit tests.

* **Automated bug-injection factory:** Generates synthetic issue instances via LLM code rewrites, procedural AST mutations, and historical patch combinations—removing reliance on scarce human-curated PRs.
* **Test-harness filtering:** Executes each target repo's test suite automatically and keeps only bugs that fail at least one existing unit test (ensuring concrete verifiable oracle checks).
* **Reusable `RepoProfiles` Docker images:** Replaces one-image-per-task bloat with shared repository-level Docker profiles (`RepoProfiles`) that spawn isolated tasks rapidly.
* **Large-scale multi-repo coverage:** Ships verified environments across `128+` popular open-source repositories spanning multiple ecosystems.
* **Synthetic task corpus (`50k+`):** Released over `52,000+` executable bug-fix task instances under `MIT` for SFT, RL, and regression evaluation.
* **`SWE-agent-LM-32B` reference model:** Fine-tuned `Qwen 2.5 Coder 32B` solely on SWE-smith trajectories to reach strong open-weights SWE-bench Verified performance.
* **Decoupled training & eval integration:** Connects directly to `SWE-agent`, `Harbor`, and `Terminal-Bench` harness runners for repeatable benchmark sweeps.
* **Reproducible container isolation:** Executes untrusted bug patches strictly inside ephemeral Docker sandboxes so failing mutations never pollute host disks.
* **Open `MIT` toolkit + dataset:** Permits unrestricted research, CI regression testing, and enterprise custom-repo task synthesis.
* **Offline CI orientation:** Targets batch benchmark farms and LoRA training pipelines rather than interactive developer laptops.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Python CLI scripts orchestrating `RepoProfiles`, bug injection, and test validation. |
| TUI | Not shipped | Standard CLI/batch logging only. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Dataset hub | Static project/dataset hosting (Hugging Face / SWE-bench); no hosted IDE. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Container dependency:** Requires a local or remote Docker daemon to build `RepoProfiles` and execute test-suite filters safely.
* **LLM provider keys:** LLM-rewrite bug injection strategies read standard API keys (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, or local OpenAI-compatible URLs).
* **Companion harnesses:** Frequently paired with `SWE-agent`, `Harbor`, and `Terminal-Bench` for scoring agent trajectories.

---

## Architecture

```mermaid
flowchart LR
    Repos["128+ Real Git Repositories"] --> Prof["RepoProfiles (Shared Docker Images)"]
    Prof --> Inject["Bug Injection (LLM Rewrite / AST / Patches)"]
    Inject --> Test["Automated Unit-Test Filter (1+ Failing Test)"]
    Test --> Corpus["52,000+ Verifiable Task Instances (MIT)"]
    Corpus --> Eval["CI Eval (Harbor / srx-agent)"]
    Corpus --> Train["LoRA / SFT Fine-Tuning (SWE-agent-LM)"]
```

---

## Empirical Metrics & Benchmarks

* **Dataset scale:** Covers `128+` repositories and `52,000+` verified synthetic bug-fix task instances (NeurIPS 2025 spotlight paper).
* **Reference model score:** `SWE-agent-LM-32B` (fine-tuned `Qwen 2.5 Coder 32B` on SWE-smith data) achieved **`40.2%` Pass@1** on SWE-bench Verified.
* **Repository baseline:** Release `v0.0.6` carries `852` GitHub stars with active commits pushed `2026-12-14` (`unmeasured` disk/runtime delta on Sharbh's own Rust crate suite).

---

## Architectural Trade-offs, Security & User Pain Points

* **Massive Docker & disk footprint:** Pulling and building `128+` repository images consumes tens to hundreds of gigabytes—completely unsuitable for desktop IDE bundling.
* **Python + Docker build farm dependency:** Requires Python environments and privileged container daemons far outside Sharbh's `<50 MB` pure-Rust `srxd`.
* **Synthetic bug realism gap:** Procedural or LLM-injected mutations sometimes skew simpler or more localized than multi-file human architectural PRs.
* **API cost to synthesize new repos:** Running LLM-based bug generation over private enterprise repositories burns significant inference tokens before training starts.
* **Slow CI wall-clock time:** Executing full test suites across thousands of synthetic bugs requires parallel cluster runners.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven `MIT` source of `52,000+` verifiable, test-filtered bug-fix tasks that unlocked reproducible open-weight coding-agent fine-tuning (`40.2%` Pass@1 on `32B`).

### How Sharbh Outperforms or Uses It

* **External CI eval & training `Interop`:** Runs offline beside `Harbor` and `Terminal-Bench` to benchmark `srx-agent` regressions and validate custom local LoRA adapters built from Sharbh's taint-scrubbed JSONL distillation traces.
* **Zero runtime footprint:** Keeps Python scripts and Docker image farms strictly outside Sharbh's desktop installs and Cargo graph.
* **Local Rust oracle alignment:** Reuses the exact fail-to-pass verification concept inside `srx-oracle` over lightweight local CoW worktrees without needing a Docker farm per task.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling Docker build farms or Python dataset generators inside desktop ADE installers.
* Treating synthetic bug mutations as a substitute for full blind holdout acceptance suites on real PRs.

---

## Primary Sources

* [SWE-bench/SWE-smith GitHub repository](https://github.com/SWE-bench/SWE-smith)
* [SWE-smith paper: Scaling Data for Software Engineering Agents (arXiv)](https://arxiv.org/abs/2504.21798)
* [SWE-smith project documentation](https://swesmith.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Axolotl Dossier](../axolotl/README.md)
* [Design Directory Index](../README.md)
