# Trail of Bits Buttercup

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [trailofbits/buttercup](https://github.com/trailofbits/buttercup)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong copyleft — incompatible with Sharbh's `Apache-2.0` core)
* **Language / Stack:** **Python / C / Java** multi-agent CRS (`OSS-Fuzz`, `ClusterFuzz`, `libFuzzer`, `Jazzer`, `tree-sitter`, `SigNoz`, Kubernetes)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Buttercup** (`trailofbits/buttercup` / `afc-buttercup`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trailofbits/buttercup` | SPDX `AGPL-3.0` | release `v1.0` | stars `1,785` | pushed `2026-11-02` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pipeline orchestration CLI and container launchers for local or cluster CRS runs. |
| **TUI** | None | Relies on CLI logs and the web UI / `SigNoz` dashboards. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No editor extension or inline diff triage UI. |
| **Web** | Partial | Integrated web orchestrator dashboard paired with `SigNoz` observability UI. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Build & harness targets:** Handles `CMake`, `Make`, and `Bazel` projects structured around `OSS-Fuzz` / `ClusterFuzz` build contracts.
* **Telemetry stack:** Connects to `SigNoz` via `OpenTelemetry` (`OTLP`) endpoints for trace capture.
* **API budget controls:** Post-competition standalone profiles bound LLM API spend during local laptop runs.

---

## Core Concepts & Technical Mechanisms

Buttercup (`trailofbits/buttercup`) is Trail of Bits' **DARPA AIxCC 2nd-place Cyber Reasoning System** (`$3M` prize at DEF CON 33). Released under `AGPL-3.0`, it automates static analysis, AI-guided fuzzing, Proof-of-Vulnerability (`PoV`) replay, and verified patching end-to-end ([arXiv:2509.10459](https://arxiv.org/abs/2509.10459)).

* **End-to-end autonomous `CRS`:** Discovers, triggers, proves, and patches real vulnerabilities without human intervention across `C/C++` and `Java` targets.
* **Orchestrator & UI plane:** Coordinates workflow stages, target builds (`CMake`, `Make`, `Bazel`), and agent tasks behind a web control interface.
* **`SigNoz` observability backend:** Streams deep structured telemetry, `OpenTelemetry` (`OTLP`) traces, and agent logs into `SigNoz` for live pipeline debugging.
* **Contextual program model (`tree-sitter`):** Parses source semantics with `tree-sitter` to build queryable program models that reduce LLM hallucinations.
* **`OSS-Fuzz` / `ClusterFuzz` backbone:** Builds fuzzing campaigns over `libFuzzer` (`C/C++`) and `Jazzer` (`Java`) with sanitizer-enabled harnesses.
* **AI-augmented mutational fuzzing:** Dynamically adapts mutations and seed guidance per target repository to reach deep vulnerability paths.
* **Crash & sanitizer triage:** Validates triggered crashes against concrete sanitizer violations before advancing candidates to repair agents.
* **Multi-agent patcher:** Generates candidate fixes from localized crash inputs and iteratively refines patches against compiler feedback.
* **Automated regression verification:** Replays generated patches against both the `PoV` input and functional test suites to block broken fixes.
* **Standalone local mode (post-AIxCC):** Added compact local deployment profiles running on developer laptops under bounded LLM API budgets alongside full `Kubernetes` clusters.

```mermaid
flowchart LR
    Target["C/C++ or Java Repo (CMake / Make / Bazel)"] --> Model["Contextual Analysis (tree-sitter Model)"]
    Model --> Fuzz["OSS-Fuzz / libFuzzer / Jazzer + AI Mutators"]
    Fuzz --> PoV["Sanitizer Crash & PoV Reproducer"]
    PoV --> Patch["Multi-Agent Patcher"]
    Patch --> Verify["PoV Replay & Regression Suite"]
    Verify --> Obs["Web UI & SigNoz Telemetry"]
```

---

## Release Notes and Feature Evolution

* **DARPA `AIxCC` Finals (`DEF CON 33`):** Won 2nd place (`$3M` prize), identifying `28` vulnerabilities across `20` CWE categories using non-reasoning LLMs ([arXiv:2509.10459](https://arxiv.org/abs/2509.10459)).
* **`v1.0` (pushed `2026-11-02`, `1,784` stars):** Active `AGPL-3.0` release adding compact local laptop profiles with bounded LLM API budgets.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to strong network copyleft (`AGPL-3.0`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `CMake` / `Make` / `Bazel` | Build | `OSS-Fuzz` / `ClusterFuzz` harnesses | Native `cargo-fuzz` / `bolero` / `proptest` |
| `libFuzzer` / `Jazzer` | Fuzzer | `C/C++` and `Java` sanitizer fuzzing | Pure-Rust `bolero` + `Miri` lanes |
| `SigNoz` (`OTLP`) | Telemetry | External APM trace server | Native sanitized `AdeSpanEvent` (`OTLP`) |
| Standalone laptop mode | Deployment | Bounded LLM API budget profile | Built-in local `srx-verify` + `srx-oracle` |
| `AGPL-3.0` license | Compliance | Strong network copyleft | Excluded; `MIT` core only |

---

## Developer Workflow Analysis

1. **Provision CRS:** Operator deploys containers locally or on `Kubernetes` with `ClusterFuzz` and `SigNoz` telemetry.
2. **Model & fuzz:** `tree-sitter` builds program context while `libFuzzer`/`Jazzer` with AI mutators hunt sanitizer crashes.
3. **Patch & replay:** Multi-agent patcher fixes the bug and replays the `PoV` plus functional tests before reporting.
4. **Sharbh approach:** Runs local `cargo-fuzz`, `bolero`, `proptest`, and `ast-grep-core` inside CoW worktrees (`srx-verify` + `srx-oracle`) with zero `AGPL-3.0` exposure or `SigNoz` server tax.

---

## Empirical Metrics and Benchmarks

* **DARPA AIxCC Finals result:** Secured **2nd place** (`$3M` prize) at DEF CON 33, identifying `28` vulnerabilities across `20` CWE categories using non-reasoning LLMs.
* **Repository baseline:** Release `v1.0` carries `1,784` GitHub stars with active commits pushed `2026-11-02`.
* **Measured ADE idle-RSS:** No standalone desktop-daemon idle-RSS or sub-second edit-loop benchmarks published (`Unmeasured` solo-ADE baseline outside containerized fuzz runs).

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` strong copyleft:** Network-triggered copyleft obligations conflict directly with Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1).
* **Heavy observability & cluster stack (pain point):** Full competition mode couples `Kubernetes`, `ClusterFuzz`, containers, and `SigNoz`—far above Sharbh's `<50 MB` idle `srxd` budget.
* **C/C++ and Java focus:** Harnesses center on `libFuzzer` and `Jazzer` rather than Rust-native `cargo-fuzz`/`bolero`/`Miri` workflows.
* **No IDE or `ChangeId` UX (pain point):** Operates as an autonomous batch security pipeline without interactive split-diff review or CoW worktree editing.
* **High API + compute spend:** AI-augmented mutational fuzzing and multi-agent patching consume significant CPU cores and LLM tokens on large targets.
* **CVEs and advisories:** Built to discover target CVEs; no public NVD CVE advisories disclosed specifically for `trailofbits/buttercup` `v1.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proven DARPA `AIxCC` 2nd-place CRS (`28` vulns across `20` CWEs, `1,784` stars, `v1.0`); end-to-end `PoV`-gated patching; `OTLP` tracing clarity. |
| **Weaknesses** | `AGPL-3.0` strong network copyleft fails Sharbh allowlist; heavy `Kubernetes` + `ClusterFuzz` + `SigNoz` footprint; `C/C++`/`Java`-centric harnesses. |
| **Opportunities** | Applying `tree-sitter` program models, `PoV`-gated regression checks, and sanitized `OTLP` spans natively in `MIT` Rust (`srx-verify` + `srx-oracle`). |
| **Threats** | Accidental `AGPL-3.0` contamination and runaway fuzzing/API compute spend if run without Broker caps. |

### Strategic Takeaways

* **SO:** Run local `cargo-fuzz`, `bolero`, `proptest`, and `ast-grep-core` on CoW worktrees inside `srx-verify` (`FF-VRF-003`).
* **WO:** Emit native sanitized `AdeSpanEvent` spans over `OTLP` without embedding heavyweight `SigNoz` servers.
* **ST:** Exclude all `AGPL-3.0` Buttercup code, prompts, and configs strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Bound local fuzz/patch spend using persistent SQLite circuit breakers and `srx-sandbox` CPU/RAM caps.

---

## Competitive Positioning and TCO

| Dimension | `Buttercup` (`AGPL-3.0`) | `Atlantis` (Research) | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` (excluded) | Mixed research (excluded) | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `K8s` + `ClusterFuzz` + `SigNoz` | Multi-node cluster | `<50 MB` local `srxd` | Zero APM tax |
| **Offline / Air-Gap** | Containerized local mode | Cluster-focused | Full `AirgapLocal` default | Local-first |
| **Primary Target** | `C/C++` and `Java` CRS | `AIxCC` targets | Rust-first + polyglot | Pre-merge loop |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AppSec Engineer** | Prove and patch real vulns autonomously. | Heavy `K8s` + `SigNoz` deployment cost. | Low for local Rust repos. | `srx-verify` + blind `srx-oracle`. |
| **Compliance Lead** | Exclude `AGPL-3.0` network copyleft. | Buttercup carries `AGPL-3.0`. | Zero; excluded from Cargo graph. | Clean-room `MIT` verification crates. |
| **Everyday Dev** | Catch bugs inside pre-merge worktrees. | Batch CRS lacks IDE split-diff UX. | Zero; runs inline per commit. | CoW worktrees + `bolero`/`cargo-fuzz`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `PoV` artifact fakes vuln repro. | Sanitizer crash check. | Signed `DSSE` receipts bound to `ChangeId`. |
| **Tampering** | Patcher disables test to pass regression. | Functional test replay. | Immutable blind `srx-oracle` holdouts. |
| **Repudiation** | Disputed patch origin or LLM decision. | `SigNoz` trace logs. | Hash-chained `srx-audit.db` timeline. |
| **Information Disclosure** | Traces leak repo secrets to APM backend. | Local deployment mode. | `srx-redact` masking before `OTLP` export. |
| **Denial of Service** | Fuzzing/LLM loop exhausts CPU and budget. | Post-AIxCC budget flags. | `srx-sandbox` caps + SQLite circuit breakers. |
| **Elevation of Privilege** | Fuzz target RCE escapes harness container. | Container isolation. | Tier 1/2 `srx-sandbox` OS confinement. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` code copied into `MIT` core** | Critical | Low | Copyleft compliance breach | `cargo-deny` / review | Reject PR; preserve clean-room boundary. |
| **Runaway fuzz/LLM API spend** | High | Medium | Budget exhaustion | Cost monitor | Enforce SQLite circuit breakers + caps. |
| **Patch fixes `PoV` but breaks semantics** | High | Medium | Regressed production code | Functional suite | Blind `srx-oracle` holdout gate. |
| **Heavy `K8s`/`SigNoz` setup breaks locally** | Medium | High | Developer cannot run scan | Setup failure | Native `<50 MB` local `srx-verify`. |
| **Target sanitizer crash escapes harness** | Critical | Low | Host OS compromise | Sandbox audit | Strict `srx-sandbox` isolation. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec engineers, DARPA `AIxCC` researchers, and security platform teams who fuzz `C/C++` and `Java` targets via `CMake`, `Make`, or `Bazel`. |
| **Positioning & Messaging** | Trail of Bits markets `Buttercup` as the `$3M` `AIxCC` 2nd-place `CRS` that proves and patches `28` vulnerabilities across `20` CWE categories. |
| **Distribution & Acquisition Channels** | GitHub distribution (`trailofbits/buttercup`, `v1.0`, `1,785` stars), Trail of Bits blog posts, DEF CON 33 talks, and [arXiv:2509.10459](https://arxiv.org/abs/2509.10459). |
| **Pricing, Packaging & Monetization** | Free `AGPL-3.0` open-source code with bounded laptop API profiles. Commercial Trail of Bits services or support terms remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Teams clone the `AGPL-3.0` repo, deploy `ClusterFuzz`, `libFuzzer`, `Jazzer`, and `SigNoz` containers on `Kubernetes`, and triage `PoV` patches. |
| **Ecosystem, Partnerships & Moats** | Built on `OSS-Fuzz`, `ClusterFuzz`, `tree-sitter`, and `SigNoz` `OTLP` telemetry. Trail of Bits security brand forms its core trust moat. |
| **Retention, Expansion & Risks** | Strong `AGPL-3.0` network copyleft blocks permissive `MIT` adoption. `Kubernetes` weight and missing Rust or IDE surfaces slow everyday developer adoption. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and weight wedge:** Trigger replacement when `AGPL-3.0` compliance audits block `Buttercup` or when teams reject `Kubernetes`, `ClusterFuzz`, and `SigNoz` server overhead.
* **Migration path to pure-Rust `MIT` crates:** Move `PoV`-gated checks to local `srx-verify` and blind `srx-oracle` (`FF-VRF-003`, `ADR-0002`, `ADR-0004`). Run `cargo-fuzz`, `bolero`, `proptest`, and `ast-grep-core` on CoW worktrees.
* **Auditability and governance counter-messaging:** Exclude all `AGPL-3.0` code, prompts, and configs (`ADR-0001`, `ADR-0006`). Emit sanitized `AdeSpanEvent` spans over `OTLP` and cap spend with `srx-sandbox` and SQLite circuit breakers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Showed at DARPA AIxCC finals (`28` vulnerabilities across `20` CWEs) that pairing `tree-sitter` program models, fuzzers, and `PoV`-gated patching fixes real bugs autonomously.
* Integrated `OTLP` tracing (`SigNoz`) clarifies multi-agent failure diagnosis.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero copying, vendoring, linking, or bundling of `AGPL-3.0` Buttercup code inside its `MIT` workspace (`ADR-0001`, `ADR-0006`).
* **Pure-Rust local PoV-to-patch (`srx-verify` + `srx-oracle`):** Runs `cargo-fuzz`, `bolero`, `proptest`, and `ast-grep-core` locally on CoW worktrees with zero `AGPL-3.0` exposure or `SigNoz` server tax (`ADR-0002`, `ADR-0004`, `FF-VRF-003`).
* **Clean-room `OTLP` observability:** Emits native sanitized `AdeSpanEvent` spans over standard `OTLP` without embedding heavyweight external APM stacks (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` strong copyleft obligations inside Sharbh source or release archives.
* Mandatory `ClusterFuzz`, Kubernetes, or `SigNoz` servers for local developer vulnerability checks.

---

## Primary Sources

* [trailofbits/buttercup GitHub repository](https://github.com/trailofbits/buttercup)
* [Trail of Bits Buttercup AIxCC announcement](https://blog.trailofbits.com)
* [Buttercup AIxCC technical paper (arXiv)](https://arxiv.org/abs/2509.10459)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Artiphishell Dossier](../artiphishell/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
