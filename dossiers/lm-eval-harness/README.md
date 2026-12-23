# LM Evaluation Harness

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [EleutherAI/lm-evaluation-harness](https://github.com/EleutherAI/lm-evaluation-harness) *(`eleuther.ai`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** evaluation framework (`lm_eval`, YAML task configs, entry-point plugins, optional `hf`/`vllm`/`sglang` extras)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LM Evaluation Harness** (`EleutherAI/lm-evaluation-harness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EleutherAI/lm-evaluation-harness` | SPDX `MIT` | release `v0.4.13` | stars `14,721` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Refactored `lm_eval` CLI (2025-12) with `run`, `ls`, and `validate` subcommands plus YAML `--config`. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Batch evaluation CLI/library. |
| **Web** | None | Feeds external leaderboards (such as Open LLM Leaderboard) rather than serving a UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Entry-point plugin system (2026-09):** External packages register model backends, filters, metrics, and aggregations via `lm_eval.*` entry points or `--plugins` without forking the repo.
* **Decoupled lightweight base install (2025-12):** Base `lm_eval` no longer bundles `torch` or `transformers`; backends install optionally (`pip install lm_eval[hf]`, `lm_eval[vllm]`).
* **Reasoning-trace stripping (2025-07):** Adds `think_end_token` argument across `hf`, `vllm`, and `sglang` backends to strip chain-of-thought reasoning traces cleanly before grading.
* **API, steering, and multimodal:** Supports batched async OpenAI-compatible `local-completions`, HF activation steering (2025-03), SGLang (2025-02), and prototype multimodal tasks (`mmmu`, linking larger suites to `lmms-eval`).

---

## Core Concepts and Technical Mechanisms

* **YAML task specifications:** Declarative task configs define prompts, `Jinja2` templates, few-shot counts, answer extraction, filters, and metrics for the Open LLM Leaderboard.
* **Refactored `lm_eval` CLI:** The command interface splits evaluation into `run`, `ls`, and `validate` subcommands driven by YAML `--config` files.
* **Decoupled lightweight base install:** Base `lm_eval` omits `torch` and `transformers` in `pyproject.toml`, so operators add `lm_eval[hf]` or `lm_eval[vllm]` only when needed.
* **Entry-point plugin architecture:** External packages register custom backends, filters, metrics, and aggregations through `lm_eval.*` entry points or `--plugins` without repository forks.
* **Multi-backend model execution:** The harness evaluates `hf`, `vllm`, `sglang`, and Apple `MPS` backends alongside batched async OpenAI-compatible `local-completions` HTTP servers.
* **Reasoning-trace removal:** The `think_end_token` parameter across `hf`, `vllm`, and `sglang` removes chain-of-thought blocks before final answer grading.
* **Steering and multimodal hooks:** `EleutherAI/lm-evaluation-harness` supports Hugging Face activation steering and prototype `mmmu` tasks, while larger multimodal suites move to `lmms-eval`.
* **Repository layout and metadata:** The tree separates core code in `lm_eval/` from `templates/`, `examples/`, `tests/`, `CITATION.bib`, and `pile_statistics.json`.
* **Security surface of extensions:** Untrusted `--plugins` modules and arbitrary `Jinja2` task templates execute Python code on the evaluation host.
* **Sharbh `Interop` boundary:** `srx-eval` calls `lm_eval` out-of-process against `srx-llm`'s `local-completions` endpoint so `srx` avoids `torch` and Python dependencies.
* **Audit and sandbox isolation:** Sharbh runs untrusted suites inside `srx-sandbox` (`ADR-0008`) with stripped secrets and records task hashes plus `think_end_token` flags in `srx-audit.db`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm Local Endpoint"] -.->|"Optional Interop (OpenAI API)"| Harness["lm_eval v0.4.13 (run / ls / validate)"]
    Harness --> Plugins["lm_eval.* Plugins and YAML Tasks"]
    Plugins --> Strip["think_end_token + Filters"]
    Strip --> Scores["Metrics and Leaderboard Report"]
```

---

## Release Notes and Feature Evolution

* **`v0.4.13` (`2026-08-31`, pushed `2026-12-21`, `14,721` stars, `3,972` forks, `MIT`):** Active reference harness adding `lm_eval.*` plugins (2026-09 on main), refactored `run`/`ls`/`validate` CLI + `--config` YAML, lighter core install without bundled `torch`, `think_end_token` CoT stripping, SGLang support, and Open LLM Leaderboard task groups.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `lm_eval/`, `docs/`, `examples/`, `templates/`, `tests/`, `scripts/`, `pyproject.toml`, `MANIFEST.in`, `CITATION.bib`, `CODEOWNERS`, `LICENSE.md`, and `pile_statistics.json`.
* **CLI interface:** Subcommands `run`, `ls`, and `validate` configured via YAML `--config` and optional `--plugins`.

---

## Developer Workflow Analysis

1. **Install base + backend:** Operator installs `lm_eval` with only the needed extra (for example `lm_eval[vllm]` or API-only base).
2. **Validate config:** Engineer inspects available tasks via `lm_eval ls` and checks YAML config with `lm_eval validate --config <config.yaml>`.
3. **Run benchmark:** CLI invokes `lm_eval run` against a local OpenAI-compatible server (`local-completions`), `vLLM`, `SGLang`, or HF checkpoint.
4. **Analyze reasoning models:** Runner applies `think_end_token` stripping, filters, and aggregations to emit comparable scores.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (offline Python batch evaluation tool; decoupled from core binary).
* **GitHub traction:** `14,721` stars, `3,972` forks, and `1,588` open issues on `EleutherAI/lm-evaluation-harness` (`MIT`), release `v0.4.13`.

---

## Security Posture, CVEs, and User Pain Points

* **Plugin and Jinja2 execution risk:** Loading untrusted `--plugins` modules or arbitrary Jinja2 task templates runs Python code on the evaluation host.
* **Dataset contamination:** Public leaderboard benchmarks can inflate scores of models trained on benchmark text; pair with private repo-level holdouts.
* **CVEs and advisories:** Verify `hf`/`torch`/`jinja2` transitive versions against NVD advisories when running local GPU backends.
* **User pain points:** `1,588` open issues; heavy backlog of community task PRs; general NLP/reasoning tasks do not directly measure multi-file ADE editing workflows.

---

## SWOT Analysis

* **Strengths:** Industry-standard `MIT` evaluation harness (`14,721` stars, `3,972` forks, Zenodo DOI), decoupled `torch`-free base install, `lm_eval.*` plugins, YAML configs, and `think_end_token` CoT handling.
* **Weaknesses:** Python-only runtime, `1,588` open issues, and broad NLP benchmark focus rather than repository-scale coding agents.
* **Opportunities:** Clean `Interop` benchmark target for `srx-eval` validating quantized local model accuracy over OpenAI-compatible HTTP endpoints.
* **Threats:** Agentic software-engineering suites (`SWE-bench`, `OSWorld`, `SEC-bench`) and private eval sets carry higher signal for ADE routing decisions than static few-shot tasks.

---

## Competitive Positioning and TCO

| Dimension | LM Eval Harness (`v0.4.13`) | Sharbh `srx-eval` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python (base without `torch`) + extras | Pure-Rust harness + optional `Interop` |
| Task focus | General LLM/NLP/reasoning few-shot suites | Multi-file Rust/ADE workflows + routing |
| Extension model | `lm_eval.*` plugins + YAML `--config` | Typed Rust traits + declarative manifests |
| CoT handling | `think_end_token` stripping | Native structured reasoning/output split |
| Integration path | OpenAI-compatible `local-completions` | Out-of-process HTTP call to `srx-llm` |

* **Operational TCO:** Calling `lm_eval` optionally over `local-completions` keeps Sharbh free of Python while letting teams compare local model candidates against public Open LLM Leaderboard numbers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Model evaluation engineer:** Wants reproducible, YAML-configured few-shot benchmarks across `vLLM`, `SGLang`, HF, and OpenAI-compatible endpoints.
* **Local-LLM router tuner:** Wants consistent `think_end_token` stripping and scores when comparing quantized coding/reasoning models.
* **Sharbh maintainer:** Wants standard NLP regression checks kept strictly outside the shipped Rust ADE binary.
* **Switching costs:** Low; `lm_eval` operates entirely out-of-process over HTTP with zero core code coupling.

---

## STRIDE Threat Model

| Category | Risk in LM Eval Harness (`v0.4.13`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Altered task YAML skews benchmark comparability | Pin harness tag (`v0.4.13`) and task SHA in receipts |
| **Tampering** | Untrusted `--plugins` executes arbitrary Python | Allowlist vetted plugins inside isolated env |
| **Repudiation** | Missing `think_end_token` or seed invalidates run | Log full CLI args and model digest in `srx-audit.db` |
| **Information Disclosure** | Ambient cloud keys exposed to eval plugins | Strip secrets from sandboxed benchmark runner |
| **Denial of Service** | Unbounded generation length hangs batch eval | Enforce strict timeout and max-token caps |
| **Elevation of Privilege** | Unsafe Jinja2/task code executes on bare host | Run untrusted task suites inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Missing `think_end_token` on reasoning model | Artificially depressed score | Medium | Output format check | Require explicit reasoning-model config |
| Untrusted `--plugins` module executed | Host code execution | Critical | Plugin allowlist | Run only reviewed plugins inside sandbox |
| Public task contamination | Overstated local model quality | Medium | Private holdout delta | Combine with private repo-level evals |
| High latency against local server | Slow CI benchmark | Low | Step timeout | Use targeted task subsets for PR checks |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Model evaluation engineers, open-weight fine-tuning teams, and local router tuners who compare quantized checkpoints against reproducible public baselines. |
| **Positioning & Messaging** | EleutherAI positions LM Evaluation Harness (`v0.4.13`) as the vendor-neutral YAML benchmark standard powering the Open LLM Leaderboard across `hf`, `vLLM`, `SGLang`, and OpenAI endpoints. |
| **Distribution & Acquisition Channels** | Distributes through `EleutherAI/lm-evaluation-harness` (`14,721` stars, `3,972` forks), PyPI (`lm_eval` with decoupled `torch`-free base), Hugging Face leaderboards, and Zenodo DOI citations. |
| **Pricing, Packaging & Monetization** | Ships at `$0` open-source (`MIT`); commercial managed evaluation services or revenue figures remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Engineer installs `lm_eval` or `lm_eval[vllm]`, runs `lm_eval ls` and `lm_eval validate --config`, and benchmarks `local-completions` endpoints with `think_end_token` CoT stripping. |
| **Ecosystem, Partnerships & Moats** | Entry-point plugin architecture (`lm_eval.*`, `--plugins`), Open LLM Leaderboard ubiquity, and multimodal sister suite `lmms-eval` form a strong academic and industry moat. |
| **Retention, Expansion & Risks** | Heavy PR backlog (`1,588` open issues), Python-only runtime, `lm_eval.*`/Jinja2 code-execution risks, and static-NLP benchmark contamination limit agentic coding relevance (`Undisclosed` retention). |

### Sharbh Counter-GTM Playbook

* Position `lm_eval` (`v0.4.13`) strictly as an optional out-of-process `Interop` benchmark target that `srx-eval` queries against `srx-llm`'s `local-completions` HTTP endpoint.
* Pair public EleutherAI scores with native `srx-eval` suites covering multi-file code, latency, security, and idle RSS. Log pinned YAML hashes and `think_end_token` settings in `srx-audit.db` (`ADR-0008`).
* Keep Python, `torch`, and unvetted `--plugins` out of `srx` release binaries by confining optional `lm_eval` runs inside `srx-sandbox` with host secrets stripped.

---

## How Sharbh Surpasses or Uses This

### What Makes LM Evaluation Harness Effective Today

* Powers industry-wide reproducible LLM benchmarking (`14,721` stars, `MIT`, `v0.4.13`) with a lighter `torch`-free base install, `lm_eval.*` entry-point plugins, YAML `--config` (`run`/`ls`/`validate`), and `think_end_token` reasoning stripping.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` target:** Runs out-of-process via `srx-eval` against `srx-llm`'s `local-completions` endpoint to verify quantized local models against public leaderboards.
* **ADE-specific coverage:** Pairs EleutherAI's NLP/reasoning tasks with multi-file code, security, latency, and idle-RSS benchmarks tailored to Sharbh.
* **Pinned, isolated runs:** Captures exact release tag, task config hash, and `think_end_token` parameters inside `srx-audit.db` with stripped host credentials.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling Python or `torch`/`transformers` inside the core ADE runtime.
* Treating static few-shot NLP tasks as sufficient proof of agentic coding quality.
* Executing unvetted `--plugins` code on a bare developer machine.

---

## Primary Sources

* [EleutherAI/lm-evaluation-harness Repository (MIT)](https://github.com/EleutherAI/lm-evaluation-harness)
* [EleutherAI/lm-evaluation-harness Releases](https://github.com/EleutherAI/lm-evaluation-harness/releases)
* [EleutherAI/lm-evaluation-harness Issues](https://github.com/EleutherAI/lm-evaluation-harness/issues)
* [EleutherAI Official Site](https://www.eleuther.ai/)

---

## Cross-References

* [EvalPlus Dossier](../evalplus/README.md)
* [SWE-bench Dossier](../swe-bench/README.md)
* [OSWorld Dossier](../osworld/README.md)
* [DeepEval Dossier](../deepeval/README.md)
* [vLLM Dossier](../vllm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
