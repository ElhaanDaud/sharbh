# Trail of Bits Buttercup

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [trailofbits/buttercup](https://github.com/trailofbits/buttercup)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong copyleft — incompatible with Sharbh's `MIT` core)
* **Language / Stack:** **Python / C / Java** multi-agent CRS (`OSS-Fuzz`, `ClusterFuzz`, `libFuzzer`, `Jazzer`, `tree-sitter`, `SigNoz`, Kubernetes)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Buttercup** (`trailofbits/buttercup` / `afc-buttercup`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trailofbits/buttercup` | SPDX `AGPL-3.0` | release `v1.0` | stars `1,784` | pushed `2026-11-02` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Buttercup (`trailofbits/buttercup`) is Trail of Bits' **DARPA AIxCC 2nd-place Cyber Reasoning System** (`$3M` prize at DEF CON 33). Released under `AGPL-3.0`, it automates static analysis, AI-guided fuzzing, Proof-of-Vulnerability (`PoV`) replay, and verified patching end-to-end.

* **End-to-end autonomous CRS:** Discovers, triggers, proves, and patches real vulnerabilities without human intervention across `C/C++` and `Java` targets.
* **Orchestrator & UI plane:** Coordinates workflow stages, target builds (`CMake`, `Make`, `Bazel`), and agent tasks behind a web control interface.
* **`SigNoz` observability backend:** Streams deep structured telemetry, OpenTelemetry traces, and agent logs into `SigNoz` for live pipeline debugging.
* **Contextual program model (`tree-sitter`):** Parses source semantics with `tree-sitter` to build queryable program models that reduce LLM hallucinations.
* **OSS-Fuzz / ClusterFuzz backbone:** Builds fuzzing campaigns over `libFuzzer` (`C/C++`) and `Jazzer` (`Java`) with sanitizer-enabled harnesses.
* **AI-augmented mutational fuzzing:** Dynamically adapts mutations and seed guidance per target repository to reach deep vulnerability paths.
* **Crash & sanitizer triage:** Validates triggered crashes against concrete sanitizer violations before advancing candidates to repair agents.
* **Multi-agent patcher:** Generates candidate fixes from localized crash inputs and iteratively refines patches against compiler feedback.
* **Automated regression verification:** Replays generated patches against both the `PoV` input and functional test suites to block broken fixes.
* **Standalone local mode (post-AIxCC):** Added streamlined local deployment profiles running on developer laptops under bounded LLM API budgets alongside full Kubernetes clusters.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Pipeline orchestration CLI and container launchers for local or cluster CRS runs. |
| TUI | Not shipped | Relies on CLI logs and the web UI / `SigNoz` dashboards. |
| Desktop GUI | Not shipped | No native desktop application. |
| IDE | Not shipped | No editor extension or inline diff triage UI. |
| Web | Supported | Integrated web orchestrator dashboard paired with `SigNoz` observability UI. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Build & harness targets:** Handles `CMake`, `Make`, and `Bazel` projects structured around `OSS-Fuzz` / `ClusterFuzz` build contracts.
* **Telemetry stack:** Connects to `SigNoz` via OpenTelemetry (`OTLP`) endpoints for trace capture.
* **API budget controls:** Post-competition standalone profiles bound LLM API spend during local laptop runs.

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **DARPA AIxCC Finals result:** Secured **2nd place** (`$3M` prize) at DEF CON 33, identifying `28` vulnerabilities across `20` CWE categories using non-reasoning LLMs.
* **Repository baseline:** Release `v1.0` carries `1,784` GitHub stars with active commits pushed `2026-11-02`.
* **Measured ADE idle-RSS:** No standalone desktop-daemon idle-RSS or sub-second edit-loop benchmarks published (`unmeasured` solo-ADE baseline outside containerized fuzz runs).

---

## Architectural Trade-offs, Security & User Pain Points

* **`AGPL-3.0` strong copyleft:** Network-triggered copyleft obligations conflict directly with Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1).
* **Heavy observability & cluster stack:** Full competition mode couples Kubernetes, `ClusterFuzz`, containers, and `SigNoz`—far above Sharbh's `<50 MB` idle `srxd` budget.
* **C/C++ and Java focus:** Harnesses center on `libFuzzer` and `Jazzer` rather than Rust-native `cargo-fuzz`/`bolero`/`Miri` workflows.
* **No IDE or `ChangeId` UX:** Operates as an autonomous batch security pipeline without interactive split-diff review or CoW worktree editing.
* **High API + compute spend:** AI-augmented mutational fuzzing and multi-agent patching consume significant CPU cores and LLM tokens on large targets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrated at DARPA AIxCC finals (`28` vulnerabilities across `20` CWEs) that pairing `tree-sitter` program models, fuzzers, and `PoV`-gated patching fixes real bugs autonomously.
* Integrated `OTLP` tracing (`SigNoz`) clarifies multi-agent failure diagnosis.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero copying, vendoring, linking, or bundling of `AGPL-3.0` Buttercup code inside its `MIT` workspace.
* **Pure-Rust local PoV-to-patch (`srx-verify` + `srx-oracle`):** Runs `cargo-fuzz`, `bolero`, `proptest`, and `ast-grep-core` locally on CoW worktrees with zero `AGPL-3.0` exposure or `SigNoz` server tax.
* **Clean-room `OTLP` observability:** Emits native sanitized `AdeSpanEvent` spans over standard `OTLP` without embedding heavyweight external APM stacks.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` strong copyleft obligations inside Sharbh source or release archives.
* Mandatory `ClusterFuzz`, Kubernetes, or `SigNoz` servers for local developer vulnerability checks.

---

## Primary Sources

* [trailofbits/buttercup GitHub repository](https://github.com/trailofbits/buttercup)
* [Trail of Bits Buttercup AIxCC announcement](https://blog.trailofbits.com)
* [Buttercup AIxCC technical paper (arXiv)](https://arxiv.org/abs/2509.10459)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Artiphishell Dossier](../artiphishell/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
