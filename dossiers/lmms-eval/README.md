# LMMs-Eval

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [EvolvingLMMs-Lab/lmms-eval](https://github.com/EvolvingLMMs-Lab/lmms-eval) *(`www.lmms-lab.com`)*
* **Access & License:** Open-source, **MIT** (`pyproject.toml`, `LICENSE` — main pipeline inherits `lm-evaluation-harness` `MIT` notice)
* **Language / Stack:** **Python** (`>=3.10`) multimodal evaluation toolkit across text, image, video, and audio tasks (`pyproject.toml`, `lmms_eval/`, `accelerate`, `datasets`, `evaluate`, `httpx`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LMMs-Eval** (`EvolvingLMMs-Lab/lmms-eval`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EvolvingLMMs-Lab/lmms-eval` | SPDX `NOASSERTION` | release `v0.7.4` | stars `4,535` | pushed `2026-12-16` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python CLI driving multimodal benchmark suites across local and OpenAI-compatible model endpoints. |
| **TUI** | None | Console progress output and summary tables; no full-screen TUI. |
| **Desktop GUI** | None | Headless Python evaluation toolkit. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Docs and portal at `www.lmms-lab.com`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`lm-evaluation-harness` MIT lineage:** Root `LICENSE` header notes the main pipeline maintains the original `MIT` license from `lm-evaluation-harness` (`Copyright (c) 2025 LMMs-Lab`), while `pyproject.toml` sets `license = "MIT"`.
* **Built-in `ruff` enforcement:** `pyproject.toml` configures `[tool.ruff.lint]` with `E4`, `E7`, `E9`, `F`, `I`, `A`, and `ASYNC` rules (`line-length = 240`, `known-first-party = ["lmms_eval"]`).
* **Domain-specific scorers:** Includes `chess>=1.11.2,<2` specifically for `MET-Bench` board-state scoring alongside `datasets`, `evaluate`, `jsonlines`, and `aiohttp`.
* **Multilingual README:** Upstream README ships documentation translations across `17` languages.

---

## Core Concepts and Technical Mechanisms

* **Unified multimodal benchmark suite:** Evaluates large multimodal models across text, image, video, and audio tasks under one harness (`lmms_eval`).
* **`lm-evaluation-harness` compatible lineage:** Preserves familiar task/pipeline ergonomics while extending inputs beyond text-only prompts (`LICENSE`, `pyproject.toml`).
* **Async HTTP endpoint evaluation:** Depends on `httpx>=0.23.3` and `aiohttp` for evaluating remote or local OpenAI-compatible vision/audio servers cleanly.
* **Hugging Face integration:** Pulls `accelerate>=0.29.1`, `datasets>=2.19.0`, and `evaluate>=0.4.0` for local checkpoint loading and metric calculation.
* **Cross-ecosystem reuse:** Also integrated by `OpenCompass` (`0.5.4`, `VLMEvalKit`-style multimodal benchmark flows).
* **Why Sharbh uses it as Interop:** Sharbh keeps core verification harnesses pure Rust and zero-Python, invoking `lmms-eval` (`MIT`) optionally inside `srx-sandbox` only when benchmarking local or remote multimodal models (`srx-llm`).

```mermaid
flowchart LR
    Model["Local / Remote VLM Endpoint"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Eval["lmms-eval v0.7.4 (MIT Python)"]
    Eval --> Media["Text / Image / Video / Audio Tasks"]
    Media --> Score["datasets + evaluate Summary Scores"]
```

---

## Release Notes and Feature Evolution

* **`v0.7.4` (`2026-10-30`, pushed `2026-12-16`, `4,535` stars, `MIT`):** Advances unified multimodal evaluation across text, image, video, and audio tasks (`pyproject.toml` version `0.7.4`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`pyproject.toml`):** `name = "lmms_eval"`, `version = "0.7.4"`, `license = "MIT"`, `license-files = ["LICENSE"]`, `requires-python = ">=3.10"`.
* **Core dependencies:** `accelerate>=0.29.1`, `aiohttp`, `chess>=1.11.2,<2`, `datasets>=2.19.0`, `evaluate>=0.4.0`, `httpx>=0.23.3`, `jsonlines`, and `ruff>=0.16.4`.
* **Lint config:** `[tool.ruff]` (`line-length = 240`, excludes `*.ipynb` and `*.md`).

---

## Developer Workflow Analysis

1. **Provision isolated venv:** Operator installs `lmms_eval` via `uv` inside a disposable Python `>=3.10` environment outside Sharbh core.
2. **Target `srx-llm` endpoint:** Point `httpx` / OpenAI-compatible flags at local or approved remote multimodal servers.
3. **Run task subset:** Execute targeted image, video, or audio evaluation benchmarks inside `srx-sandbox`.
4. **Archive receipts:** Store release tag (`v0.7.4`), task list, and JSONL summary metrics inside `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,535` stars on `EvolvingLMMs-Lab/lmms-eval` (`MIT`), release `v0.7.4`.
* **Evaluation latency / accuracy:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Remote dataset code risk:** Hugging Face `datasets>=2.19.0` benchmarks can carry remote script loaders; disable untrusted remote dataset code execution inside `srx-sandbox`.
* **GitHub SPDX `NOASSERTION`:** Because root `LICENSE` prepends an explanatory comment line referencing `lm-evaluation-harness`, GitHub SPDX auto-detection reports `NOASSERTION` even though `pyproject.toml` declares `MIT`.
* **Large multimodal downloads:** Image, video, and audio benchmark datasets consume substantial bandwidth and disk space.
* **User pain points:** Heavy Python/`accelerate`/`datasets` runtime deps; `ruff>=0.16.4` bundled in runtime dependencies rather than dev extras; large media download times.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`pyproject.toml`, `lm-evaluation-harness` lineage), broad text/image/video/audio coverage (`v0.7.4`), async `httpx`/`aiohttp` support, and `17`-language README reach.
* **Weaknesses:** Pre-`1.0` (`v0.7.4`), heavy Python/media download footprint, runtime `ruff` dependency bloat, and SPDX `NOASSERTION` header quirk.
* **Opportunities:** Gives Sharbh a focused multimodal `Interop` benchmark runner without duplicating video/audio evaluation loaders in Rust.
* **Threats:** Competes with `OpenCompass` + `VLMEvalKit` and `lm-eval-harness` plugins for multimodal benchmarking mindshare.

---

## Competitive Positioning and TCO

| Dimension | LMMs-Eval (`v0.7.4`) | Sharbh Core Eval (`srx`) |
| --- | --- | --- |
| Primary license | `MIT` (`pyproject.toml`) | Clean-room `MIT` core |
| Modality scope | Text, image, video, audio | Code/text verification native |
| Runtime | Python `>=3.10` + `accelerate`/`datasets` | Pure Rust (zero Python core) |
| Endpoint protocol | `httpx` / `aiohttp` async | Local-first `srx-llm` router |
| Dependency hygiene | Bundles `ruff` in runtime deps | Zero dev tools in runtime binary |
| Role in Sharbh | Optional multimodal `Interop` | Core deterministic gate |

* **Operational TCO:** Reusing `lmms-eval` optionally keeps heavy multimodal video/audio dataset dependencies completely outside Sharbh's core binary.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multimodal ML engineer:** Wants one `MIT` toolkit benchmarking text, image, video, and audio models over local or OpenAI-compatible APIs.
* **Research team:** Wants `lm-evaluation-harness`-familiar structure with specialized scorers (for example `MET-Bench` chess state).
* **Evaluation operator:** Wants async `httpx`/`aiohttp` throughput against local inference engines without writing custom glue.
* **Switching costs:** Low; outputs are standard `jsonlines` and `evaluate` scores shared across Python eval frameworks.

---

## STRIDE Threat Model

| Category | Risk in LMMs-Eval (`v0.7.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | External model endpoint spoofed | Pin endpoint URLs and TLS certs |
| **Tampering** | Dataset revision drifts silently | Pin Hugging Face dataset commit hashes |
| **Repudiation** | Missing task/version hides regression | Record `v0.7.4` + config hash in `srx-audit.db` |
| **Information Disclosure** | Eval sends private screenshots externally | Run local-only unless egress approved |
| **Denial of Service** | Giant video dataset fills local disk | Enforce disk/cache quotas in `srx-sandbox` |
| **Elevation of Privilege** | `datasets` `trust_remote_code` executes script | Block remote code execution in datasets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `trust_remote_code` runs malicious loader | Host compromise | Critical | Loader flag policy | Disable remote code and run in `srx-sandbox` |
| Video/audio dataset exhausts disk | Run aborted | Medium | Disk quota alert | Store eval cache in disposable scratch dir |
| GitHub shows `NOASSERTION` SPDX | False license flag | Low | Root `LICENSE` read | Record verified `MIT` from `pyproject.toml` |
| Unpinned `datasets` changes split | Non-comparable score | Medium | Hash check | Pin release `v0.7.4` and dataset SHA |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multimodal AI researchers, VLM builders, and model-evaluation teams testing text, image, video, and audio models across standard benchmarks. |
| **Positioning & Messaging** | Markets a one-for-all `MIT` multimodal evaluation toolkit (`www.lmms-lab.com`, `v0.7.4`) extending `lm-evaluation-harness` ergonomics to frontier multimodal tasks. |
| **Distribution & Acquisition Channels** | Distributed via `EvolvingLMMs-Lab/lmms-eval` (`4,535` stars, `v0.7.4`), PyPI (`lmms_eval`), and `17`-language README documentation. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source Python toolkit (`$0`). Commercial revenue or lab sponsorship totals are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Academic and lab-led adoption via reproducible benchmark leaderboards, `lm-evaluation-harness` familiarity, and rapid multimodal task additions. |
| **Ecosystem, Partnerships & Moats** | Inherits `lm-evaluation-harness` structure, Hugging Face `datasets`/`evaluate`/`accelerate` integration, and wide international reach (`17` languages). |
| **Retention, Expansion & Risks** | Heavy multimodal dataset downloads, runtime `ruff` dependency bloat, and overlap with `OpenCompass`/`VLMEvalKit` fragment user adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke `lmms-eval` optionally inside `srx-sandbox` when teams benchmark multimodal endpoints served by `srx-llm`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's coding-agent verification pure Rust and offline-first while attaching `lmms-eval` `jsonlines` scores as receipts in `srx-audit.db`.
* **Boundary messaging:** Disable Hugging Face `trust_remote_code`, enforce disk quotas for media datasets, and keep Python/`accelerate` outside Sharbh core (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes LMMs-Eval Effective Today

* Unifies text, image, video, and audio benchmarking under one `MIT` Python harness (`4,535` stars, `v0.7.4`) with `lm-evaluation-harness` lineage and async `httpx`/`aiohttp` scoring.

### How Sharbh Outperforms or Uses It

* **Optional multimodal `Interop`:** Calls `lmms-eval` inside `srx-sandbox` strictly when evaluating multimodal models against local or approved endpoints.
* **Lean pure-Rust core:** Avoids shipping Python, `accelerate`, `datasets`, `ruff`, or gigabytes of media fixtures inside Sharbh.
* **Strict provenance and safety:** Blocks `trust_remote_code` dataset execution and archives exact `v0.7.4` task configs inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing `datasets` loaders to run arbitrary remote Python code during evaluation.
* Bundling dev linters (`ruff`) inside production runtime dependency lists.
* Prepending non-SPDX comments to `LICENSE` files without clean license headers.

---

## Primary Sources

* [EvolvingLMMs-Lab/lmms-eval Repository (MIT)](https://github.com/EvolvingLMMs-Lab/lmms-eval)
* [LMMs-Eval Official Website](https://www.lmms-lab.com)
* [LMMs-Eval `pyproject.toml`](https://github.com/EvolvingLMMs-Lab/lmms-eval/blob/main/pyproject.toml)

---

## Cross-References

* [OpenCompass Dossier](../opencompass/README.md)
* [lm-eval-harness Dossier](../lm-eval-harness/README.md)
* [EvalPlus Dossier](../evalplus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
