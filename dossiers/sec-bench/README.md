# SEC-bench

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [SEC-bench/SEC-bench](https://github.com/SEC-bench/SEC-bench) (`sec-bench.github.io`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python 3.12+** + **Docker** (`>200 GB` disk recommended; `secb/`, `config.example.toml`, `run_preprocessor.sh`, `pyproject.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SEC-bench** (`SEC-bench/SEC-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SEC-bench/SEC-bench` | SPDX `MIT` | stars `116` | pushed `2026-01-27` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `python -m secb.preprocessor.*` modules and `run_preprocessor.sh` with rich terminal output. |
| **TUI** | None | Rich progress logs only; no interactive TUI workbench. |
| **Desktop GUI** | None | Headless benchmark framework. |
| **IDE** | None | Evaluates external coding agents (`SWE-agent`, `OpenHands`, `Aider`, `smolagents`). |
| **Web** | Partial | Public leaderboard at `sec-bench.github.io` and dataset on Hugging Face (`SEC-bench/SEC-bench`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Environment variables:** Reads `GITHUB_TOKEN`, `GITLAB_TOKEN`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `HF_TOKEN_PATH`, and `HF_HOME` from shell profile or `.env`.
* **Preprocessor pipeline:** Executes `secb.preprocessor.seed` (`--input-dir`, `--output-file`, `--verbose`) and `secb.preprocessor.report` (`--lang`, `--type`).
* **Disk requirement:** README recommends `>200 GB` free disk space for containerized Docker vulnerability instances.

---

## Core Concepts and Technical Mechanisms

* **Automated OSV and CVE synthesis:** A multi-agent pipeline converts raw `OSV` entries and `CVE` records into reproducible `Docker` vulnerability instances inside `secb/`.
* **Seed preprocessor CLI:** Operators invoke `secb.preprocessor.seed` with `--input-dir`, `--output-file`, and `--verbose` flags to materialize benchmark tasks.
* **Report and wrapper scripts:** The `secb.preprocessor.report` module filters metrics by `--lang` and `--type`, paired with the root `run_preprocessor.sh` entrypoint.
* **Dual security task grading:** Tasks evaluate agents on proof-of-concept exploit synthesis and vulnerability patch generation, with extension points for fuzzers and static analyzers.
* **Supported external agent harnesses:** `SEC-bench/SEC-bench` benchmarks `SWE-agent`, `OpenHands`, `Aider`, and `smolagents` inside isolated evaluation containers.
* **Configuration and Python manifest:** Root configuration lives in `config.example.toml`, while Python `3.12+` dependencies ship through `pyproject.toml` and `requirements.txt`.
* **Credential environment variables:** Preprocessor and runner scripts read `GITHUB_TOKEN`, `GITLAB_TOKEN`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `HF_TOKEN_PATH`, and `HF_HOME`.
* **Heavy container storage floor:** Upstream documentation recommends over `200 GB` of free disk space for cached `Docker` vulnerability images.
* **Dataset and academic release:** UIUC and Purdue researchers distribute the benchmark via Hugging Face (`SEC-bench/SEC-bench`), `sec-bench.github.io`, and [the NeurIPS 2025 SEC-bench paper](https://arxiv.org/abs/2506.11791).
* **Sharbh defensive `Interop` scope:** Sharbh runs `srx-agent` on patch tasks only alongside `CVE-Bench` and `CyberGym` without `Docker` or Python inside `srx`.
* **Ephemeral sandbox isolation:** Sharbh disables container egress (`ADR-0007`), strips host tokens via `ByoProxyInjected`, and records pinned commit SHAs in `srx-audit.db`.

```mermaid
flowchart LR
    Src["OSV Database + CVE Records"] --> Prep["Multi-Agent Preprocessor (secb)"]
    Prep --> Dock["Containerized Vulnerability Instances (over 200 GB)"]
    Dock --> Agents["SWE-agent / OpenHands / Aider / srx-agent"]
    Agents --> Score["PoC Generation + Patching Scores"]
```

---

## Release Notes and Feature Evolution

* **Rolling `main` (`pushed 2026-01-27`, `116` stars, `15` forks, `6` open issues, `MIT`, no tagged releases):** NeurIPS 2025 security benchmark releasing automated OSV/CVE preprocessing, Dockerized PoC/patching evaluation, Hugging Face dataset, and public leaderboard (`sec-bench.github.io`).

---

## Application Settings, Keybindings, and Configuration Schema

* **TOML config template:** Ships root `config.example.toml` alongside `pyproject.toml`, `requirements.txt`, and `run_preprocessor.sh`.
* **Package directory:** Organizes preprocessing and evaluation code inside `secb/`.

---

## Developer Workflow Analysis

1. **Provision isolated Docker host:** Operator allocates Python `3.12+`, Conda (recommended), and `>200 GB` disk on an isolated benchmark machine.
2. **Configure tokens securely:** Engineer supplies `GITHUB_TOKEN`, `GITLAB_TOKEN`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, and `HF_TOKEN_PATH` in isolated env/secrets.
3. **Preprocess OSV/CVE instances:** Team runs `secb.preprocessor.seed` and `secb.preprocessor.report` (or loads the Hugging Face dataset).
4. **Benchmark patching quality:** Operator runs Sharbh's `srx-agent` against patching tasks inside isolated containers alongside `CVE-Bench` and `CyberGym`.

---

## Empirical Metrics and Benchmarks

* **Infrastructure floor (upstream README):** Python `3.12+`, Docker, and `>200 GB` recommended disk space.
* **Sharbh baseline score:** `Unmeasured` inside Sharbh's harness (external `Interop` security benchmark target).
* **GitHub traction:** `116` stars, `15` forks, and `6` open issues on `SEC-bench/SEC-bench` (`MIT`).

---

## Security Posture, CVEs, and User Pain Points

* **Live vulnerable software execution:** Running real CVE Docker instances with PoC exploit tasks requires strict network isolation and zero host credential mounts.
* **Dual-use PoC safeguards:** Sharbh focuses evaluation strictly on defensive vulnerability patching and static verification inside authorized sandboxes.
* **Plaintext token env vars:** Exporting four high-value tokens into shell profiles increases leak risk if containers inherit host env.
* **User pain points:** `>200 GB` disk footprint, no tagged GitHub releases, and quiet commit history since `2026-01-27`.

---

## Architectural Trade-offs and Limitations

* **External heavy CI benchmark vs ADE core:** Never embedded inside `srx` or `srxd`; invoked strictly as an optional external `Interop` security evaluation suite.
* **Patching vs PoC focus:** Pairs well with `CyberGym` and `CVE-Bench` to measure Sharbh's defensive patching accuracy objectively.
* **Heavy storage baseline:** `>200 GB` Docker cache restricts local laptop execution to dedicated CI runners.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license, automated OSV/CVE instance generation, NeurIPS 2025 academic rigor, both PoC and patching tasks, and very low issue count (`6`).
* **Weaknesses:** Huge `>200 GB` Docker disk requirement, no tagged releases, quiet pushes since `2026-01-27`, and shell-env token setup.
* **Opportunities:** Gives Sharbh a reproducible external `Interop` security-patching benchmark complementing `SWE-bench`, `CVE-Bench`, and `CyberGym`.
* **Threats:** Live vulnerable containers risk lateral movement or secret theft if run outside network-isolated CI hosts.

---

## Competitive Positioning and TCO

| Dimension | SEC-bench (`MIT`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python `3.12+` + Docker (`>200 GB`) | External CI `Interop` suite |
| Data source | Automated OSV + CVE pipeline | Target agent under test (`srx-agent`) |
| Task focus | PoC generation + patching | Defensive patching evaluation |
| Credential custody | Shell env exports | Isolated CI secrets / `ByoProxyInjected` |
| Complementary suites | `CVE-Bench`, `CyberGym`, `SWE-bench` | Unified security scorecard |

* **Operational TCO:** Treating SEC-bench as an isolated external CI `Interop` suite validates defensive patching without burdening developer laptops with `>200 GB` of Docker images.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants reproducible, OSV/CVE-grounded Docker tasks to measure agent vulnerability-patching quality.
* **Eval operator:** Wants automated preprocessing pipelines that scale across languages and vulnerability types without manual container authoring.
* **Compliance team:** Needs strict network isolation and defensive-only task scoping whenever real CVE containers execute.
* **Switching costs:** Low; Dockerized benchmark instances accept standard patches emitted by any agent harness.

---

## STRIDE Threat Model

| Category | Risk in SEC-bench | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Public CVE fixes memorized during training | Pair with private holdout security fixes |
| **Tampering** | Generated PoC alters grading script inside container | Keep evaluator read-only outside guest scope |
| **Repudiation** | Rolling `main` without tags blurs benchmark version | Pin exact Git commit SHA in `srx-audit.db` |
| **Information Disclosure** | Host tokens mounted into vulnerable CVE container | Strip all tokens inside eval container |
| **Denial of Service** | `>200 GB` Docker cache fills CI runner disk | Dedicated ephemeral runner with image pruning |
| **Elevation of Privilege** | Live exploit escapes misconfigured Docker daemon | Rootless/VM isolation with egress disabled |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Vulnerable CVE container reaches LAN | Lateral network compromise | Critical | Firewall check | Disable outbound egress during eval runs |
| Host API token leaks into container env | Multi-provider credential theft | Critical | Env allowlist | Never pass host secrets to guest containers |
| `>200 GB` Docker image cache exhausts disk | Failed CI batch | Medium | Disk watermark | Prune old images on ephemeral runners |
| Untagged `main` breaks reproducibility | Uncomparable patch scores | Low | SHA pinning | Pin benchmark commit SHA per release |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI agent researchers, security benchmark operators, and evaluation engineers testing automated vulnerability patching (`116` stars). |
| **Positioning & Messaging** | NeurIPS 2025 automated OSV and CVE Docker benchmark grading coding agents on PoC exploit generation and defensive vulnerability patching. |
| **Distribution & Acquisition Channels** | Academic paper ([NeurIPS 2025 SEC-bench paper](https://arxiv.org/abs/2506.11791)), GitHub (`SEC-bench/SEC-bench`), Hugging Face dataset (`SEC-bench/SEC-bench`), and `sec-bench.github.io` leaderboard. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` harness (`$0` plus operator API keys for OpenAI/Anthropic); commercial plans and customer counts are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Research-driven adoption via Hugging Face dataset pulls and `secb.preprocessor` Docker runs comparing `SWE-agent`, `OpenHands`, `Aider`, and `smolagents`. |
| **Ecosystem, Partnerships & Moats** | UIUC and Purdue academic backing plus automated OSV/CVE instance synthesis create high reproducibility alongside `CVE-Bench` and `CyberGym`. |
| **Retention, Expansion & Risks** | Heavy `>200 GB` Docker footprint, missing GitHub release tags, quiet commits since `2026-01-27`, and plaintext env tokens restrict workstation use. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `SEC-bench` as an optional CI `Interop` benchmark target for `srx-agent` defensive patching alongside `CVE-Bench` and `CyberGym`, keeping `>200 GB` images off laptops.
* **Zero-lock-in land-and-expand path:** Pin exact `SEC-bench` commit SHAs, strip host API keys, block container egress (`ADR-0007`), and store reproducible patch scorecards inside `srx-audit.db`.
* **Boundary messaging:** Keep `SEC-bench` isolated in ephemeral CI labs so `MIT` `srx` stays lean and focuses strictly on verified defensive patching rather than live exploit generation.

---

## How Sharbh Surpasses or Uses This

### What Makes SEC-bench Effective Today

* Automates real-world OSV and CVE benchmark generation (`MIT`, `116` stars) into reproducible Docker tasks for both PoC and patching, documented in [the NeurIPS 2025 SEC-bench paper](https://arxiv.org/abs/2506.11791).

### How Sharbh Outperforms or Uses It

* **Dedicated defensive `Interop`:** Runs `srx-agent` against SEC-bench patching tasks on network-isolated CI runners with zero Docker/Python bundled into `srx`.
* **Pinned reproducible scoring:** Records exact benchmark commit SHAs, model IDs, and patch receipts inside `srx-audit.db` alongside `CVE-Bench` and `CyberGym`.
* **Zero secret exposure:** Strips host API keys and disables outbound egress inside every live CVE evaluation container (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `>200 GB` Docker storage footprint imposed on developer workstations.
* Exporting plaintext GitHub, GitLab, OpenAI, and Anthropic tokens into shared shell profiles.
* Untagged rolling `main` benchmarks lacking pinned release receipts.

---

## Primary Sources

* [SEC-bench/SEC-bench Repository (MIT)](https://github.com/SEC-bench/SEC-bench)
* [SEC-bench Leaderboard (sec-bench.github.io)](https://sec-bench.github.io)
* [NeurIPS 2025: SEC-bench Paper](https://arxiv.org/abs/2506.11791)

---

## Cross-References

* [CVE-Bench Dossier](../cve-bench/README.md)
* [CyberGym Dossier](../cybergym/README.md)
* [SWE-bench Dossier](../swe-bench/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
