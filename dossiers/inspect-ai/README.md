# Inspect AI (UK AISI)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [UKGovernmentBEIS/inspect_ai](https://github.com/UKGovernmentBEIS/inspect_ai)
* **Access & License:** Open-source, **MIT** (`UKGovernmentBEIS/inspect_ai`, UK AI Security Institute)
* **Language / Stack:** Python `3.11+` (`uv`), CLI (`inspect eval`, `inspect view`), VS Code extension, `Docker`/`Kubernetes`/`Proxmox` sandboxing, companion `inspect_evals` (200+ benchmarks)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Inspect AI** (UK AISI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `UKGovernmentBEIS/inspect_ai` | SPDX `MIT` | release `0.3.298` | stars `3,596` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `inspect eval`, `inspect view`, `inspect score`, and log-management commands (`Python 3.11+` / `uv`). |
| **TUI** | Partial | Live progress bars and sample scoring summaries inside terminals. |
| **Desktop GUI** | None | No standalone desktop app; inspects transcripts via browser UI or VS Code. |
| **IDE** | Full | Official VS Code extension for running, viewing, and debugging evaluation tasks. |
| **Web** | Full | Local `inspect view` web app exploring recorded trajectories, tokens, and tool calls. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sandbox backend selection:** `--sandbox docker|k8s|proxmox` isolates dangerous evaluation tasks without altering task logic.
* **Model target flags:** `--model <provider/model>` swaps between cloud APIs and local `vllm/` or `ollama/` endpoints reproducibly.
* **Pinning discipline:** Avoid floating `uvx inspect-ai`; pin exact `0.3.x` versions inside CI lockfiles to meet Sharbh SBOM hygiene.
* **Log output:** Writes structured `.eval` transcript archives consumed by `inspect view` and CI gate scripts.

---

## Core Concepts and Technical Mechanisms

`Inspect AI` (`0.3.298`, `MIT`, `3,586` stars), built by the UK AI Security Institute (`AISI`), is a declarative Python evaluation framework for measuring model capability, safety, and multi-turn agent behavior reproducibly across standardized benchmark suites.

* **Composable Task primitives:** Structures every eval from three Python building blocks: `Datasets` (prompts/metadata), `Solvers` (CoT, multi-turn, ReAct loops), and `Scorers` (exact match, symbolic parsers, LLM-graded judges).
* **Companion `inspect_evals` catalog:** Ships 200+ community-maintained benchmarks spanning coding (`SWE-bench`), reasoning (`GPQA`), cyber safety, and agent suites (`GAIA`).
* **Multi-provider and local routing:** Targets `OpenAI`, `Anthropic`, `Google`, `Mistral`, `Groq`, `AWS Bedrock`, `Azure`, plus local zero-egress `vLLM` and `Ollama` servers.
* **Built-in agent and `MCP` tools:** Supports ReAct loops, multi-agent handoffs with shared history, custom tools, `MCP` servers, bash, Python, web browsing, and text editing.
* **Isolated execution sandboxes:** Executes risky code-generation or cyber evaluations inside `Docker`, `Kubernetes`, or `Proxmox` sandboxes.
* **Visual log viewer (`inspect view`):** Serves a local browser UI inspecting every token, message turn, tool invocation, and per-sample score transcript.
* **VS Code authoring extension:** Steps through, runs, and debugs eval tasks interactively inside VS Code.
* **CI/CD regression gating:** Exits with structured pass/fail assertions allowing teams to gate model swaps or prompt updates on safety/accuracy thresholds.
* **Offline sovereign execution:** Runs completely air-gapped when pointed at local OpenAI-compatible inference servers and pre-cached datasets.
* **Rapid release cadence:** Active daily maintenance (`0.3.298`, pushed `2026-12-19`) backed by public-sector AI safety engineering.

```mermaid
flowchart LR
  Task["Inspect Task (Dataset + Solver + Scorer)"] --> CLI["inspect eval (Python 3.11+, MIT)"]
  CLI --> LLM["Cloud APIs or Local vLLM / Ollama"]
  CLI --> Sand["Sandbox (Docker / K8s / Proxmox)"]
  Sand --> Tools["Bash / Python / MCP Tools / Multi-Agent"]
  CLI --> Logs[".eval Transcript Archives"]
  Logs --> View["inspect view (Web UI / VS Code)"]
```

---

## Release Notes and Feature Evolution

* **`0.3.298` (`3,586` stars, pushed `2026-12-19`):** Fast daily `MIT` release line supporting `MCP` tools, multi-agent handoffs, `Docker`/`K8s`/`Proxmox` sandboxes, and `.eval` archives.
* **`inspect_evals` expansion:** Companion repo grew past 200+ reusable benchmark tasks covering coding, reasoning, and safety.
* **Sharbh intake status (verified `2026-12-20`):** External CI/eval **`Interop`** only; zero Python `3.11+` or `uv` inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--sandbox docker\|k8s\|proxmox` | CLI flag | Selects task isolation backend | External CI runner only |
| `--model <provider/model>` | CLI flag | Targets cloud or local `vLLM`/`Ollama` | Zero-egress local endpoint |
| `.eval` archive | Output | Full transcript + score bundle | Kept blind from authors |
| `inspect view` | Web cmd | Local browser transcript inspector | Offline eval triage |
| `uv.lock` / exact pin | Packaging | Reproducible `0.3.x` dependency graph | Required; ban floating `uvx` |

---

## Developer Workflow Analysis

1. **Task definition:** Safety or QA engineer composes `Dataset`, `Solver`, and `Scorer` in Python (or imports a task from `inspect_evals`).
2. **Isolated CI execution:** CI invokes pinned `inspect eval` with `--sandbox` and `--model`, writing `.eval` logs and exiting on pass/fail thresholds.
3. **Human transcript triage:** Reviewers inspect `.eval` failures in `inspect view` or VS Code while withholding raw holdout traces from authoring agents.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,586` GitHub stars, release `0.3.298`, pushed `2026-12-19`, license `MIT`.
* **Catalog breadth:** Companion `inspect_evals` hosts 200+ prebuilt benchmark implementations.
* **Benchmark note:** Sharbh contains no committed `inspect eval` run table grading `srx-agent` inside this repository (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Python `3.11+` runtime boundary:** Requires Python, `uv`, and optional `Docker`/`Kubernetes`/`Proxmox` backends—unsuitable for embedding in pure-Rust `srxd`.
* **Batch eval orientation:** Designed for offline CI scoring rather than `<16 ms` interactive ADE editing, PTY persistence, or live worktree orchestration.
* **Floating `uvx` supply-chain risk:** Unpinned PyPI execution violates Sharbh's reproducible SBOM and lockfile pinning rules.
* **Raw holdout trace visibility:** Showing raw `.eval` failure transcripts directly to authoring agents risks overfitting and reward hacking.
* **API spend amplification:** Running 200+ `inspect_evals` tasks across frontier models incurs high token bills without strict sample caps.
* **CVE status:** `Undisclosed` in repo snapshot; monitor Python dependency lockfiles and sandbox escape advisories.

---

## SWOT Analysis

* **Strengths:** Mature `MIT` framework backed by UK AISI; 200+ `inspect_evals` tasks; `Docker`/`K8s`/`Proxmox` isolation; local offline `vLLM`/`Ollama` support.
* **Weaknesses:** Python `3.11+`/`uv` runtime; batch-oriented CI ergonomics; high token cost on full suites; floating `uvx` hazard if unpinned.
* **Opportunities:** Run pinned `inspect eval` suites externally to benchmark Sharbh agent releases reproducibly against open safety/coding catalogs.
* **Threats:** Exposing `.eval` holdout logs to authoring loops causes reward hacking; unpinned PyPI dependencies break SBOM guarantees.

### Strategic Takeaways

* Treat `Inspect AI` as an external benchmark CI runner while keeping daily blind-holdout verification inside pure-Rust `srx-oracle`.
* Enforce strict lockfile pinning and token/sample caps on every external `inspect eval` job.

---

## Competitive Positioning and TCO

| Dimension | `Inspect AI` (`MIT` Python) | Custom ad-hoc pytest evals | `srx-oracle` (Pure Rust) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS + API tokens) | `$0` OSS + API tokens | `MIT` (`$0`) | Core strictly `MIT` |
| **Runtime Deps** | Python `3.11+` + `uv` + `Docker` | Python + scripts | Pure Rust (`0` Python) | Zero Python in `srxd` |
| **Benchmark Catalog** | 200+ (`inspect_evals`) | Hand-rolled | Local repo specs/oracles | Blind-holdout native |
| **Holdout Leakage Guard** | Manual `.eval` handling | Manual | `AuthorView` vs `AuditorView` | Struct-enforced blind |
| **Offline / Air-Gap** | Yes (`vLLM`/`Ollama`) | Custom | Full offline default | Local-first |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AI Safety Lead** | Run reproducible cyber/safety evals. | Unpinned tools and high token bills. | Low; pin `0.3.298` in CI. | Isolated CI `Interop` runner. |
| **Agent Engineer** | Catch regressions before merge. | Raw traces leak into author prompts. | Zero; native `srx-oracle`. | `VerificationEnvelope` summaries. |
| **Platform Ops** | Run air-gapped eval benchmarks. | Cloud-only eval SaaS blocked. | Low; target local `vLLM`. | Zero-egress CI integration. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Floating `uvx` pulls compromised PyPI wheel. | Lockfile pinning guidance. | Enforce pinned `uv.lock` + hashes in CI. |
| **Tampering** | Eval target escapes sandbox to alter scorer. | `--sandbox docker\|k8s\|proxmox`. | Keep scorer outside target container. |
| **Repudiation** | Disputed benchmark regression score. | `.eval` archive transcripts. | Hash `.eval` artifacts into release notes. |
| **Information Disclosure** | Holdout `.eval` traces fed to coding agent. | Manual access control. | Block `.eval` mounts from author workers. |
| **Denial of Service** | 200+ suite burns API budget overnight. | CLI sample limits. | Enforce hard token/sample caps per run. |
| **Elevation of Privilege** | Risky cyber eval runs on bare host. | Mandatory container sandbox flag. | Fail CI if `--sandbox` is omitted. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Holdout leakage via `.eval`** | High | Medium | Overfitted / invalid scores | Mount/ACL audit | Separate auditor & author workspaces. |
| **Runaway API token spend** | High | Medium | Unexpected CI invoice | Token budget cap | Set strict `--limit` and cost ceilings. |
| **Unpinned PyPI breakage** | Medium | High | Non-reproducible eval runs | Lockfile diff check | Pin `0.3.298` + hashes. |
| **Missing `--sandbox` backend** | Critical | Low | Host executes unsafe eval code | CI config lint | Require `docker`/`k8s`/`proxmox`. |
| **Python runtime drift** | Low | Medium | Failing eval CLI startup | CI image check | Isolate inside versioned runner image. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI safety researchers, benchmark engineers, and enterprise evaluation teams who run reproducible capability, cyber-safety, and multi-turn agent evals in CI. |
| **Positioning & Messaging** | Built by UK AI Security Institute (`AISI`), `Inspect AI` (`0.3.298`) positions itself as the open `MIT` standard for composable `Dataset`, `Solver`, and `Scorer` evaluations. |
| **Distribution & Acquisition Channels** | GitHub (`UKGovernmentBEIS/inspect_ai`, `3,596` stars), `inspect.aisi.org.uk`, Python `uv` / PyPI (`inspect eval`), official VS Code extension, and companion `inspect_evals` (`200+` tasks). |
| **Pricing, Packaging & Monetization** | Pure open-source `MIT` (`$0`) public-sector evaluation framework. Users fund frontier API tokens or local `vLLM`/`Ollama` and `Docker`/`Kubernetes`/`Proxmox` compute (`None` commercial tiers). |
| **Sales Motion & Adoption Loop** | Safety and QA teams adopt `inspect_evals` (`SWE-bench`, `GPQA`, `GAIA`) for reproducible CI regression gates, then triage `.eval` trajectories via `inspect view` and VS Code. |
| **Ecosystem, Partnerships & Moats** | UK AISI institutional credibility, `200+` prebuilt `inspect_evals` benchmarks, `MCP` support, and multi-backend `Docker`/`K8s`/`Proxmox` isolation anchor public and enterprise safety adoption. |
| **Retention, Expansion & Risks** | `.eval` archives and custom solvers embed into CI pipelines. Floating `uvx` supply-chain drift, high full-suite API spend, and holdout trace leakage into author prompts pose risks. |

### Sharbh Counter-GTM Playbook

* **Optional external eval bridge:** Position `Inspect AI` strictly as an out-of-process `Interop` CI runner (`FF-EVL-001`) that benchmarks Sharbh releases reproducibly against `200+` `inspect_evals` tasks with pinned `0.3.298` `uv.lock` manifests (`ADR-0006`).
* **Zero-lock-in daily verification:** Keep routine code checks inside pure-Rust `MIT` `srx-oracle` with `#[serde(deny_unknown_fields)]` `AuthorView` versus `AuditorView` isolation, `EvidenceTier` subordination, and `VerificationEnvelope` summaries (`ADR-0004`, `ADR-0007`).
* **Boundary counter-messaging:** Keep Python `3.11+`, `uv`, and container eval infrastructure completely outside `srxd` (`ADR-0001`, `ADR-0003`, `ADR-0008`). Isolate optional `inspect eval` jobs behind `Cedar` read-only mounts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature, `MIT`-licensed benchmark catalog (`inspect_evals`, 200+ tasks) with reproducible solver/scorer semantics and `MCP` support.
* Flexible `Docker`/`Kubernetes`/`Proxmox` sandboxing for high-risk cyber and code evals.
* Local `inspect view` transcript UI works completely offline against local model servers.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Runs version-pinned `inspect eval` strictly inside external CI/benchmark runners aimed at local zero-egress endpoints or isolated sandboxes—zero Python in `srxd` (`ADR-0001`, `ADR-0006`, `FF-EVL-001`).
* **Native blind-holdout verification inside ADE:** Everyday coding verification runs in pure-Rust `srx-oracle` using `#[serde(deny_unknown_fields)]` `AuthorView` vs `AuditorView` structs, `EvidenceTier` subordination, and `VerificationEnvelope` requirement-ID summaries (`ADR-0004`, `ADR-0007`).
* **Sandboxed mounts and policy gates:** Isolates optional Inspect AI runs behind CLI boundaries, `Cedar` authorization, and read-only host mounts (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Python `3.11+` or `uv` runtime bundled inside Sharbh core binaries.
* No floating `uvx` installs bypassing pinned lockfiles and SBOM checks.
* No exposure of raw holdout failure traces to authoring agent loops.

---

## Primary Sources

* [UKGovernmentBEIS/inspect_ai GitHub repository](https://github.com/UKGovernmentBEIS/inspect_ai)
* [Inspect AI official documentation](https://inspect.aisi.org.uk/)
* [UK AISI inspect_evals benchmark catalog](https://github.com/UKGovernmentBEIS/inspect_evals)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
