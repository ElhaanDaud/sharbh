# SWE-smith (`SWE-bench/SWE-smith`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [SWE-bench/SWE-smith](https://github.com/SWE-bench/SWE-smith)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** + **Docker** (`RepoProfiles`, synthetic bug injection, automated test-harness filtering)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SWE-smith** (`SWE-bench/SWE-smith`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SWE-bench/SWE-smith` | SPDX `MIT` | release `v0.0.6` | stars `852` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python CLI scripts manage `RepoProfiles`, bug injection, and test validation. |
| **TUI** | None | Standard CLI and batch logs only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No editor extension. |
| **Web** | Partial | Static project and dataset hosting (Hugging Face / SWE-bench); no hosted IDE. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Container dependency:** Needs a local or remote Docker daemon to build `RepoProfiles` and run test filters safely.
* **LLM provider keys:** LLM-rewrite bug injection reads `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, or local OpenAI-compatible URLs.
* **Companion harnesses:** Pairs with `SWE-agent`, `Harbor`, and `Terminal-Bench` for scoring agent trajectories.
* **Dataset export format:** Publishes `52,000+` executable bug-fix instances under `MIT` for SFT, RL, and regression evaluation.

---

## Core Concepts and Technical Mechanisms

SWE-smith (`v0.0.6`, NeurIPS 2025 spotlight) is an `MIT` automated pipeline that builds shared `Docker` environments and synthesizes `52,000+` verifiable software-engineering tasks by injecting bugs into real repositories.

* **Bug-injection factory:** Creates synthetic issues via `LLM` rewrites, procedural `AST` mutations, and historical patch mixes without waiting on human PRs.
* **Test-harness filtering:** Runs each repo's test suite and keeps only bugs that fail at least one unit test as a verifiable oracle.
* **Shared `RepoProfiles` images:** Replaces one-image-per-task bloat with reusable repository `Docker` profiles that spawn isolated tasks fast.
* **Multi-repo coverage (`128+`):** Ships verified execution environments across `128+` open-source repositories in multiple ecosystems.
* **Synthetic corpus (`52,000+`):** Releases `52,000+` executable bug-fix instances under `MIT` for SFT, RL, and regression evaluation.
* **`SWE-agent-LM-32B` model:** Fine-tuned `Qwen 2.5 Coder 32B` solely on SWE-smith trajectories to hit `40.2%` Pass@1 on `SWE-bench Verified`.
* **Harness decoupling:** Plugs into `SWE-agent`, `Harbor`, and `Terminal-Bench` runners for repeatable benchmark sweeps.
* **Ephemeral `Docker` isolation:** Runs untrusted patches inside disposable containers so failing mutations never pollute host disks.
* **Open `MIT` toolkit:** Permits unrestricted research, CI regression tests, and custom enterprise repo task synthesis.
* **Batch CI focus:** Targets benchmark farms and `LoRA` training pipelines rather than interactive developer laptops.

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

## Release Notes and Feature Evolution

* **NeurIPS 2025 spotlight publication:** Introduced `RepoProfiles` and `52,000+` verified synthetic bug-fix tasks across `128+` repos ([arXiv:2504.21798](https://arxiv.org/abs/2504.21798)).
* **`v0.0.6` (`852` stars, pushed `2026-12-14`):** Active `MIT` release supporting `Harbor` and `Terminal-Bench` integration.
* **Sharbh intake status (verified `2026-12-20`):** Permanent offline CI eval and training **`Interop`** kept outside desktop installers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `RepoProfiles` | Docker | Shared per-repo image cache | CI benchmark farm only |
| `OPENAI_API_KEY` / base URL | Env var | Drives LLM-rewrite bug injection | Never stored in guest runs |
| `Harbor` / `Terminal-Bench` | Harness | Scores agent task trajectories | Offline `srx-agent` eval |
| Fail-to-pass filter | Validation | Keeps bugs failing `1+` unit tests | Mirrored in `srx-oracle` |
| `MIT` dataset license | Legal | Permits research & CI reuse | Tracked in eval SBOM |

---

## Developer Workflow Analysis

1. **Select target repos:** CI team picks `RepoProfiles` across `128+` repositories on a dedicated benchmark runner.
2. **Synthesize bug corpus:** Batch job injects `AST` or `LLM` mutations and filters for `1+` failing unit tests.
3. **Evaluate `srx-agent`:** `Harbor` executes `srx-agent` against selected tasks to detect regression drops.
4. **Train local `LoRA` adapters:** Teams pair corpus data with Sharbh's taint-scrubbed `JSONL` distillation traces.
5. **Keep laptops clean:** Desktop ADE installs carry zero `Python` dataset scripts or `Docker` image farms.

---

## Empirical Metrics and Benchmarks

* **Dataset scale:** Covers `128+` repositories and `52,000+` verified synthetic bug-fix task instances (NeurIPS 2025 spotlight paper).
* **Reference model score:** `SWE-agent-LM-32B` (fine-tuned `Qwen 2.5 Coder 32B` on SWE-smith data) reached `40.2%` Pass@1 on SWE-bench Verified.
* **Repository baseline:** Release `v0.0.6` carries `852` GitHub stars with active commits pushed `2026-12-14` (`Unmeasured` disk/runtime delta on Sharbh's Rust crate suite).

---

## Security Posture, CVEs, and User Pain Points

* **Massive `Docker` disk footprint:** Building `128+` repo images consumes tens to hundreds of gigabytes, unsuitable for desktop bundling.
* **`Python` + `Docker` farm cost:** Needs privileged container daemons far outside Sharbh's `<50 MB` pure-Rust `srxd`.
* **Synthetic realism gap:** Procedural or `LLM`-injected bugs can skew simpler than multi-file human architectural PRs.
* **Synthesis token cost:** Running `LLM` bug injection on private enterprise repos spends substantial API budget before training begins.
* **Slow CI wall-clock:** Running full test suites across thousands of synthetic bugs demands parallel cluster runners.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.0.6` as of `2026-12-20`; privileged `Docker` daemon access stays the key operational risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Open `MIT` toolkit (`852` stars, `v0.0.6`); `52,000+` verifiable tasks; `128+` `RepoProfiles`; proven `40.2%` Pass@1 `32B` fine-tune. |
| **Weaknesses** | Huge `Docker` disk footprint; privileged daemon dependency; synthetic bug simplicity bias; high `LLM` synthesis cost. |
| **Opportunities** | Benchmark `srx-agent` regressions offline via `Harbor` and refine local `LoRA` adapters (`FF-EVL-001`). |
| **Threats** | Overfitting agent prompts to synthetic bugs rather than blind real-world PR acceptance suites. |

### Strategic Takeaways

* **SO:** Run SWE-smith offline beside `Harbor` and `Terminal-Bench` to track `srx-agent` regressions (`FF-EVL-001`).
* **WO:** Reuse the fail-to-pass concept inside `srx-oracle` over lightweight local `CoW` worktrees (`ADR-0001`, `ADR-0002`).
* **ST:** Pair synthetic suites with blind real-PR holdouts and taint-scrubbed distillation traces (`ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Docker` build farms or `Python` synthesis scripts in desktop ADE installers (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `SWE-smith` (`MIT` `Interop`) | Hand-Curated Benchmarks | `Sharbh srx-oracle` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` + compute/LLM) | High human labeling cost | `MIT` core (`$0`) | Open eval |
| **Idle Footprint** | `10s-100s GB` `Docker` farm | Small test suites | Zero daemon, `CoW` worktree | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs pre-pulled images | Full offline | Full `AirgapLocal` default | Local-first |
| **Task Realism** | Synthetic (`AST` / `LLM`) | High real-PR fidelity | Real blind PR holdouts | Ground truth |
| **Sharbh Status** | Offline CI `Interop` | Companion eval target | Built-in local verifier | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Eval Engineer** | Measure agent regressions at scale. | Scarce human-curated PR bugs. | Zero; invoke offline in CI. | `Harbor` + SWE-smith lane. |
| **ML Fine-Tuner** | Train small local coding models. | Few executable trajectory sets. | Low; `MIT` task format. | Taint-scrubbed `JSONL` mix. |
| **Solo Developer** | Verify real PR edits fast. | `Docker` farm breaks laptop UX. | Zero; run `srx-oracle` local. | Fast `CoW` worktree oracle. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged dataset file alters scores. | Dataset checksums / HF pins. | Pin task SHA inside CI manifest. |
| **Tampering** | Patch modifies test suite to pass. | Ephemeral container isolation. | Separate test files inside `srx-oracle`. |
| **Repudiation** | Disputed benchmark regression run. | Harness trajectory logs. | Record corpus hash in CI receipt. |
| **Information Disclosure** | Private repo leaks during `LLM` inject. | Local OpenAI-compat option. | Keep private repos off external APIs. |
| **Denial of Service** | Runaway test loop fills CI disk. | Container timeouts / quotas. | Cap worker runtime and disk use. |
| **Elevation of Privilege** | Guest escapes privileged `Docker`. | Ephemeral runner isolation. | Use rootless/microVM CI hosts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CI disk exhaustion (`128+` images)** | High | High | Halted eval pipeline | Disk alert | Prune unused `RepoProfiles` images. |
| **Synthetic overfitting bias** | High | Medium | Inflated eval score | Real-PR holdout check | Pair with `SWE-bench` / blind PRs. |
| **Runaway `LLM` synthesis bill** | Medium | Medium | Budget overrun | Token cost alert | Prefer `AST` mutation or local model. |
| **Flaky unit-test oracle** | Medium | High | Noisy regression signal | Repeated seed test | Quarantine unstable task instances. |
| **Privileged `Docker` exposure** | Critical | Low | CI runner compromise | Runner sandbox audit | Run evals in isolated CI workers. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets ML fine-tuning engineers and CI evaluation teams needing large executable bug-fix corpora across `128+` real repositories. |
| **Positioning & Messaging** | Positions as an `MIT` automated task factory (`v0.0.6`, `852` stars) delivering `52,000+` test-filtered synthetic tasks via shared `RepoProfiles` `Docker` images. |
| **Distribution & Acquisition Channels** | Distributes through `SWE-bench/SWE-smith` on `GitHub`, `Hugging Face` dataset exports, `swesmith.com`, and NeurIPS 2025 (`arXiv:2504.21798`) research citations. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` software and dataset artifacts; users fund `Docker` CI runner capacity and optional `LLM`-rewrite API tokens (`Undisclosed` commercial funding). |
| **Sales Motion & Adoption Loop** | Teams pull `RepoProfiles`, filter `AST` or `LLM` bug mutations for failing tests, fine-tune `LoRA` models, and benchmark via `Harbor` or `Terminal-Bench`. |
| **Ecosystem, Partnerships & Moats** | Proven with `SWE-agent-LM-32B` (`40.2%` Pass@1 on `SWE-bench Verified`) and tight integration across `SWE-bench`, `Harbor`, and `Terminal-Bench`. |
| **Retention, Expansion & Risks** | Expands via custom enterprise repo synthesis; risks include `10s-100s GB` `Docker` disk bloat, privileged daemon exposure, and synthetic bug simplicity bias. |

### Sharbh Counter-GTM Playbook

* **Optional CI and training bridge:** Keep `SWE-smith` strictly as an offline CI evaluation and `LoRA` training `Interop` (`FF-EVL-001`) paired with `Harbor` and `Terminal-Bench`, excluded from desktop `srx` installers (`ADR-0006`, `ADR-0008`).
* **Zero-lock-in local verification path:** Mirror its fail-to-pass oracle inside pure-Rust `srx-oracle` over lightweight `CoW` worktrees (`ADR-0001`, `ADR-0002`, `ADR-0007`) while feeding taint-scrubbed `JSONL` traces into local fine-tunes.
* **Clear desktop boundary:** Keep `Python` synthesis scripts and `128+` `Docker` build farms out of `<50 MB` `srxd`, pairing synthetic sweeps with blind real-PR holdouts (`ADR-0005`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven `MIT` source of `52,000+` verifiable, test-filtered bug-fix tasks enabling open-weight coding-agent fine-tuning (`40.2%` Pass@1 on `32B`).

### How Sharbh Outperforms or Uses It

* **External CI eval and training `Interop`:** Runs offline beside `Harbor` and `Terminal-Bench` to benchmark `srx-agent` regressions and validate local `LoRA` adapters from taint-scrubbed `JSONL` traces (`ADR-0001`, `ADR-0006`, `FF-EVL-001`).
* **Zero runtime footprint:** Keeps `Python` scripts and `Docker` image farms strictly outside Sharbh's desktop installs and Cargo graph (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Local Rust oracle alignment:** Reuses the fail-to-pass verification model inside `srx-oracle` over lightweight local `CoW` worktrees without a `Docker` farm per task (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling `Docker` build farms or `Python` dataset generators inside desktop ADE installers.
* Treating synthetic bug mutations as a replacement for blind holdout acceptance suites on real PRs.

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
