# OSWorld

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [xlang-ai/OSWorld](https://github.com/xlang-ai/OSWorld) (`os-world.github.io`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (`desktop-env` PyPI) + VMware / VirtualBox / Docker+KVM / AWS / Azure VM harness (`desktop_env/`, `mm_agents/`, `evaluation_examples/`, `uv.lock`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OSWorld** (`xlang-ai/OSWorld`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `xlang-ai/OSWorld` | SPDX `Apache-2.0` | release `desktop-env-v1.0.3` | stars `3,323` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `run.py`, `quickstart.py`, `show_result.py`, and PyPI `desktop-env` evaluation runners. |
| **TUI** | None | Console logging and `monitor/` output only. |
| **Desktop GUI** | Partial | Drives real virtualized desktop OS environments (Ubuntu/Windows/etc.) under test. |
| **IDE** | None | Benchmarks external multimodal computer-use agents. |
| **Web** | Partial | Explorer viewer and leaderboard at `os-world.github.io` (`explorer.html`). |
| **Mobile** | None | Desktop OS benchmark focus. |
| **Tablet** | None | No tablet target. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Multi-hypervisor runners:** Supports VMware/VirtualBox on bare metal, Docker with KVM on virtualized hosts, plus parallelized AWS and Azure execution.
* **Environment configs:** Ships `.envrc`, `.mise.toml`, `pyproject.toml`, `requirements.txt`, `uv.lock`, and `SETUP_GUIDELINE.md`.
* **Agent adapters:** Houses multimodal baselines inside `mm_agents/` alongside `gemini_action_parser.py` and `desktop_env/`.

---

## Core Concepts and Technical Mechanisms

* **Real-OS multimodal benchmark:** Evaluates open-ended tasks across live desktop applications and OS shells as defined in [the NeurIPS 2024 OSWorld paper](https://arxiv.org/abs/2404.07972).
* **`OSWorld-Verified` task suite:** Repairs community-reported task definitions in `evaluation_examples/` and refines state signals for reliable `desktop-env` evaluation.
* **CLI entrypoints and monitors:** Executes benchmark runs through `run.py`, `quickstart.py`, `show_result.py`, and runtime trace logs inside `monitor/`.
* **Multi-hypervisor VM backends:** Hosts isolated guest OS snapshots across `VMware`, `VirtualBox`, `Docker+KVM`, `AWS`, and `Azure` runners.
* **Multimodal agent adapters:** Isolates baseline model adapters inside `mm_agents/` and uses `gemini_action_parser.py` to parse GUI actions.
* **VM driver package (`desktop_env/`):** Exposes observation screenshots, accessibility state, and mouse-keyboard primitives through the PyPI `desktop-env` interface.
* **Pre-downloaded init-state caches:** Caches VM snapshot images ahead of execution to cut cold-boot setup latency across benchmark workers.
* **Parallel cloud evaluation:** Distributes `OSWorld-Verified` task shards across `AWS` workers to complete full runs under one hour.
* **Deterministic Python packaging:** Pins dependencies and developer toolchains via `pyproject.toml`, `uv.lock`, `requirements.txt`, `setup.py`, `.envrc`, and `.mise.toml`.
* **Distribution and explorer UI:** Publishes `packaging/` release artifacts alongside the interactive task viewer `explorer.html` at `os-world.github.io`.
* **Isolated grading and egress control:** Blocks `169.254.169.254` metadata and host-LAN traffic inside eval VMs while Sharbh records `srx-audit.db` traces via `ADR-0007`.
* **Clean `Interop` boundary:** Evaluates future `srx-computer` automation via external `Interop` runs and does not bundle Python, `Conda`, or hypervisors into `srx`.

```mermaid
flowchart LR
    Tasks["evaluation_examples/ (OSWorld-Verified)"] --> Vm["VMware / VirtualBox / Docker+KVM / AWS"]
    Vm --> Agent["Target Computer-Use Agent (srx-computer)"]
    Agent --> Act["GUI + CLI Actions Inside Isolated VM"]
    Act --> Eval["Automated State Evaluator + Explorer"]
```

---

## Release Notes and Feature Evolution

* **`desktop-env-v1.0.3` (`2026-11-10`, pushed `2026-12-21`, `3,323` stars, `607` forks, `Apache-2.0`):** Active benchmark adding Docker+KVM VM hosting (`2024-10`), pre-downloaded init-state caches (`2025-05`), and **OSWorld-Verified** with parallel AWS evaluation (`2025-07`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Python manifest:** Managed via `pyproject.toml`, `uv.lock`, `requirements.txt`, and `setup.py`.
* **Project directories:** Organizes VM drivers in `desktop_env/`, agents in `mm_agents/`, tasks in `evaluation_examples/`, and packaging in `packaging/`.

---

## Developer Workflow Analysis

1. **Choose hypervisor backend:** Engineer selects VMware/VirtualBox (bare metal), Docker+KVM, or parallel AWS/Azure cloud VMs.
2. **Install `desktop-env`:** Operator prepares the Python environment via `uv.lock` / `requirements.txt` and `SETUP_GUIDELINE.md`.
3. **Run target agent:** Harness launches isolated desktop snapshots and feeds screen/OS state to the agent under test.
4. **Score verified tasks:** Team reviews task pass rates and error traces using `show_result.py` and `monitor/`.

---

## Empirical Metrics and Benchmarks

* **Parallel cloud runtime (upstream README):** AWS parallelization reduces full `OSWorld-Verified` evaluation to under `1 hour`.
* **Sharbh baseline score:** `Unmeasured` inside Sharbh's harness (external `Interop` benchmark target for `srx-computer`).
* **GitHub traction:** `3,323` stars, `607` forks, and `217` open issues on `xlang-ai/OSWorld` (`Apache-2.0`), release `desktop-env-v1.0.3`.

---

## Security Posture, CVEs, and User Pain Points

* **Privileged VM/KVM attack surface:** Running arbitrary computer-use actions requires strict VM network egress blocking so test tasks cannot touch host LANs or steal cloud IAM metadata.
* **Heavy infrastructure footprint:** Full desktop VM images consume substantial RAM, disk, and setup time (`SETUP_GUIDELINE.md`).
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `217` open issues; nested virtualization quirks; complex Conda/Docker+KVM/AWS setup.

---

## Architectural Trade-offs and Limitations

* **Heavy full-OS benchmark vs ADE runtime:** Evaluates desktop GUI agents; never embedded inside `srx` or `srxd` binaries.
* **Vision-action focus vs developer CLI speed:** Measures mouse/keyboard desktop tasks rather than Rust latency, idle RSS, or `SCIP` refactoring accuracy.
* **Ideal external `Interop` target:** Complements `SWE-bench` (coding) and `CVE-Bench` (security) when validating `srx-computer`.

---

## SWOT Analysis

* **Strengths:** Canonical `Apache-2.0` desktop computer-use benchmark (`3,323` stars, NeurIPS 2024), active daily commits, `OSWorld-Verified` fixes, and AWS/Docker+KVM runners.
* **Weaknesses:** Heavy VM/KVM/cloud setup, `217` open issues, and high compute cost per evaluation run.
* **Opportunities:** Gives Sharbh's future `srx-computer` module an objective, community-accepted computer-use benchmark alongside `AccessKit` diff verification.
* **Threats:** Rapid desktop app updates and public task leakage require pairing `OSWorld-Verified` with private enterprise GUI holdout tasks.

---

## Competitive Positioning and TCO

| Dimension | OSWorld (`desktop-env-v1.0.3`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + VMware / KVM / AWS | External `Interop` eval target |
| Core target | Real-OS multimodal GUI agents | Future `srx-computer` under test |
| Isolation | Full disposable desktop VM | CoW worktrees + `Landlock`/`Seatbelt` |
| Evaluation speed | Under `1 hour` (parallel AWS) | Scheduled CI benchmark job |
| Complementary suites | `SWE-bench`, `Harbor` | Unified release readiness scorecard |

* **Operational TCO:** Treating OSWorld strictly as an external `Interop` CI suite validates real desktop automation without adding hypervisors or Python to Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Computer-use engineer:** Wants reproducible real-OS benchmark tasks to compare multimodal GUI automation accuracy across releases.
* **Infrastructure operator:** Wants Docker+KVM and parallel AWS runners to keep full desktop evaluation cycles under one hour.
* **Security team:** Needs full VM isolation with blocked host-LAN and metadata-endpoint access during untrusted agent runs.
* **Switching costs:** Low; `OSWorld` evaluates external agents through clean action/observation interfaces.

---

## STRIDE Threat Model

| Category | Risk in OSWorld (`desktop-env-v1.0.3`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Public tasks memorized during model pretraining | Pair with private holdout GUI tasks |
| **Tampering** | Agent alters evaluator state inside guest VM | Isolate grading scripts outside guest write access |
| **Repudiation** | Unlogged GUI clicks hide failure causes | Record action logs in `srx-audit.db` |
| **Information Disclosure** | Guest VM reaches AWS IAM metadata endpoint | Block `169.254.169.254` and host LAN in VM |
| **Denial of Service** | Stalled VM snapshots consume cloud quota | Hard per-task timeouts and auto-teardown |
| **Elevation of Privilege** | Vulnerable hypervisor / Docker+KVM flag | Unprivileged runners with zero host mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Guest VM accesses host LAN or cloud metadata | Cloud credential compromise | Critical | Firewall policy check | Enforce egress deny-list on eval VPC |
| Nested virtualization disabled on host | Evaluation fails to boot | Medium | Preflight KVM check | Route CI jobs to AWS/bare-metal runner |
| Heavy init-state cache fills disk | Incomplete eval run | Medium | Disk watermark | Prune old snapshots automatically |
| Flaky UI timing causes false fail | Noisy pass-rate trend | Low | Multi-run variance | Track `OSWorld-Verified` with retry bounds |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multimodal foundation-model researchers, computer-use agent teams, and QA benchmark engineers testing real-OS GUI and shell execution. |
| **Positioning & Messaging** | Positions as the canonical NeurIPS 2024 `Apache-2.0` desktop computer-use benchmark, upgraded with `OSWorld-Verified` and sub-1-hour parallel AWS execution. |
| **Distribution & Acquisition Channels** | Distributes `desktop-env-v1.0.3` (`3,323` stars, `607` forks) via `xlang-ai/OSWorld`, PyPI (`desktop-env`), and the public leaderboard at `os-world.github.io`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` Python harness and task definitions; users pay their own VMware, Docker+KVM, Azure, or AWS VM cloud bills (`Undisclosed` commercial funding). |
| **Sales Motion & Adoption Loop** | Academic-and-leaderboard pull: install `desktop-env` via `uv.lock`, run `mm_agents/` baselines inside VMs, score with `show_result.py`, and publish leaderboard scores. |
| **Ecosystem, Partnerships & Moats** | Cross-hypervisor support (VMware, VirtualBox, Docker+KVM, AWS, Azure), init-state caches, and [the NeurIPS 2024 OSWorld paper](https://arxiv.org/abs/2404.07972) anchor industry adoption. |
| **Retention, Expansion & Risks** | Leaderboard prestige drives repeat runs, while `217` open issues, nested virtualization quirks, public task leakage, and `Unmeasured` Sharbh scores limit runtime utility. |

### Sharbh Counter-GTM Playbook

* Position `OSWorld-Verified` strictly as an external scheduled `Interop` CI benchmark for `srx-computer`, paired with `SWE-bench` and `CVE-Bench` on release scorecards.
* Keep Sharbh developers on zero-hypervisor native workflows (`CoW` worktrees, `Landlock`/`Seatbelt`, and deterministic `AccessKit` diff verification via `ADR-0007`) without bundling Python or Conda.
* Block `169.254.169.254` and host LAN egress inside eval VMs, add private holdout tasks, and log actions in `srx-audit.db` under an `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes OSWorld Effective Today

* Established the open-source (`Apache-2.0`, `3,323` stars) standard for real-OS multimodal agent evaluation grounded in [the NeurIPS 2024 OSWorld paper](https://arxiv.org/abs/2404.07972), upgraded with `OSWorld-Verified` and parallel AWS execution under one hour.

### How Sharbh Outperforms or Uses It

* **Zero-hypervisor ADE core:** Evaluates future `srx-computer` automation externally over `Interop` without bundling Python, Conda, or VM images into `srx`.
* **Accessibility-first execution:** Pairs visual GUI benchmarks with deterministic `AccessKit`/accessibility-tree diffs and strict blast-radius approvals (`ADR-0007`).
* **Hardened eval isolation:** Blocks host-LAN/metadata egress and logs action traces alongside `SWE-bench` and latency/RSS metrics.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy desktop VM and Conda/Docker+KVM dependencies inside developer runtimes.
* Cloud eval VMs lacking strict metadata-endpoint egress blocks.
* Measuring only task completion while ignoring action safety, latency, and auditability.

---

## Primary Sources

* [xlang-ai/OSWorld Repository (Apache-2.0)](https://github.com/xlang-ai/OSWorld)
* [OSWorld Official Site (os-world.github.io)](https://os-world.github.io/)
* [NeurIPS 2024: OSWorld Paper](https://arxiv.org/abs/2404.07972)

---

## Cross-References

* [SWE-bench Dossier](../swe-bench/README.md)
* [Cua Dossier](../cua/README.md)
* [LongHorizon-Harness Dossier](../longhorizon-harness/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
