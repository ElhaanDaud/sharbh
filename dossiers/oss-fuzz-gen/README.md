# OSS-Fuzz-Gen

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/oss-fuzz-gen](https://github.com/google/oss-fuzz-gen)
* **Access & License:** Open-source, **Apache-2.0** *(archived read-only upstream; snapshot `v1.0`, pushed `2026-11-10`)*
* **Language / Stack:** Python orchestration, `Docker` / `OSS-Fuzz` build environments, `Fuzz Introspector` coverage feedback, `ClusterFuzzLite` outputs, multi-provider LLM APIs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OSS-Fuzz-Gen** (`google/oss-fuzz-gen`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/oss-fuzz-gen` | SPDX `Apache-2.0` | release `v1.0` | stars `1,455` | pushed `2026-11-10` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python CLI scripts orchestrating LLM generation, `Docker` builds, and coverage evaluation (`v1.0` archived). |
| **TUI** | None | Batch CI stdout logs and HTML/JSON experiment reports. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | None | Batch CI tool only; no editor extension. |
| **Web** | Partial | Emits static HTML experiment/coverage reports; no interactive live web service. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Container dependency:** Requires `Docker` plus `OSS-Fuzz` base builder images and sanitizer toolchains on Linux hosts.
* **Provider credentials:** Reads LLM API keys from host env vars; CI jobs must pin budgets carefully because multi-round compile/refine loops multiply token consumption.
* **Archived maintenance note:** Because `google/oss-fuzz-gen` is archived at `v1.0`, teams should pin snapshots and monitor security advisories inside underlying `OSS-Fuzz` / `ClusterFuzzLite` images.
* **Native Rust alternative:** For Rust crates, `cargo-fuzz` + `bolero` inside `srx-verify` achieve fast local coverage feedback with zero `Docker`/`OSS-Fuzz` image bloat.

---

## Core Concepts and Technical Mechanisms

`OSS-Fuzz-Gen` (`v1.0`, `Apache-2.0`, `1,455` stars, `ARCHIVED`) is Google's LLM-driven fuzz-harness generator. It replaces one-shot prompt generation with a closed generate, compile, run, measure coverage, and refine loop executed inside `OSS-Fuzz` `Docker` environments.

* **Closed compiler and coverage loop:** Rejects uncompilable targets automatically and feeds compiler errors plus line/branch coverage back to the LLM across refinement rounds.
* **`Fuzz Introspector` integration:** Queries static/dynamic coverage reports to target uncovered functions, dead zones, and fuzz blockers instead of already-covered entrypoints.
* **Polyglot target synthesis:** Generates fuzz drivers for `C`, `C++`, `Java`, `Python`, and `Rust` projects matching standard `OSS-Fuzz` project definitions.
* **Multi-provider LLM adapters:** Connects to `OpenAI`, `Anthropic`, and `Google GenAI` APIs to interpret target signatures and synthesize valid driver inputs.
* **Agentic build generation:** Includes heuristic build-fixing agents attempting to compile arbitrary repositories inside containerized environments.
* **Crash validation and false-positive filtering:** Combines constraint checks with context-aware crash triage to suppress invalid harness setup bugs before reporting.
* **`OSS-Fuzz` / `ClusterFuzzLite` packaging:** Emits standard `build.sh`, `project.yaml`, seed corpora, and sanitizer configs (`ASan`, `UBSan`) ready for continuous fuzzing CI.
* **Benchmark evaluation harness:** Measures generated target compilation rate, code coverage lift, and discovered crashes across standardized benchmark suites.
* **Archived repository status:** Snapshot shows `status ARCHIVED` (last push `2026-11-10`, final tag `v1.0`), freezing upstream maintenance.
* **Narrow defect class:** Focuses on memory corruption, panics, and crashes reached by byte inputs rather than authorization, `IDOR`, or business-logic flaws.

```mermaid
flowchart LR
  Intro["Fuzz Introspector (Coverage Gaps)"] --> Gen["LLM Harness Generator (Python, v1.0)"]
  Gen --> Build["OSS-Fuzz Docker Build + Sanitizer Compile"]
  Build --> Run["Fuzz Execution + Coverage Capture"]
  Run --> Filter["Crash Validation and False-Positive Filter"]
  Filter --> Out["ClusterFuzzLite / OSS-Fuzz Targets"]
  Run --> Gen
```

---

## Release Notes and Feature Evolution

* **`v1.0` final release (`1,455` stars, pushed `2026-11-10`):** Repository transitioned to read-only `ARCHIVED` status on GitHub, halting new upstream features and patches.
* **Reference pattern preserved:** Demonstrated measurable coverage advantages from pairing `Fuzz Introspector` gaps with compiler-verified refinement loops.
* **Sharbh intake status (verified `2026-12-20`):** External batch CI **`Interop`** only; superseded locally for Rust by `srx-verify` over `cargo-fuzz`/`bolero`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `build.sh` / `project.yaml` | Output | Standard `OSS-Fuzz` target files | Emitted to external CI only |
| `ASan` / `UBSan` configs | Sanitizer | Memory/UB detection inside container | Kept outside `srxd` |
| `Fuzz Introspector` | Input | Identifies uncovered target functions | Pattern reused in `srx-verify` |
| LLM API env vars | Host env | Cloud provider keys for synthesis | Proxy-injected, strict caps |
| `v1.0` pinned snapshot | Source | Frozen `ARCHIVED` release tag | Monitor base image CVEs |

---

## Developer Workflow Analysis

1. **Gap discovery:** `Fuzz Introspector` lists uncovered functions and fuzz blockers in a target `C`/`C++`/`Java`/`Python`/`Rust` repo.
2. **Closed synthesis loop:** Python orchestrator generates harnesses, compiles them inside `OSS-Fuzz` `Docker` images, measures coverage, and retries failed builds.
3. **CI triage:** Validated harnesses and seed corpora feed `ClusterFuzzLite` or `OSS-Fuzz` CI pipelines after crash filtering.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,455` GitHub stars, release `v1.0`, pushed `2026-11-10`, status `ARCHIVED`, license `Apache-2.0`.
* **Operational weight:** Full `Docker` + `OSS-Fuzz` toolchain pulls gigabytes of language builder images (`Unmeasured` exact GB in repo), targeting batch CI servers rather than laptops.
* **Benchmark note:** Sharbh contains no internal run comparing archived `oss-fuzz-gen` `v1.0` coverage lift against `srx-verify` Rust harness loops.

---

## Security Posture, CVEs, and User Pain Points

* **Archived upstream repo:** Frozen at `v1.0` after `2026-11-10`; no further model adapter updates, bug fixes, or Python dependency patches arrive upstream.
* **Heavy `Docker` + `OSS-Fuzz` footprint:** Pulling gigabytes of language builder images conflicts with fast interactive desktop ADE workflows.
* **Blind to logic and auth bugs:** Synthesized fuzzers detect crashes, panics, and memory corruption—missing `IDOR`, `Cedar` policy bypasses, or domain logic errors.
* **False-positive harness crashes:** Generated drivers that violate internal API preconditions trigger spurious crashes requiring triage.
* **Python orchestration outside Rust:** Sits outside Sharbh's pure-Rust workspace and adds external API token cost on multi-round loops.
* **CVE status:** `Undisclosed` in repo snapshot; unmaintained Python deps inside an archived repo accumulate drift over time.

---

## SWOT Analysis

* **Strengths:** Proven `Apache-2.0` closed-loop fuzz synthesis design; integrates `Fuzz Introspector`, `ASan`/`UBSan`, and `ClusterFuzzLite` cleanly; polyglot support.
* **Weaknesses:** **Archived** upstream at `v1.0`; heavy `Docker` image footprint; Python runtime; blind to auth/logic flaws; harness false positives.
* **Opportunities:** Reimplement the closed generate/compile/coverage/refine pattern in pure Rust (`srx-verify` + `cargo-fuzz` + `bolero`) cached by `(ast_hash, spec_hash)`.
* **Threats:** Unpatched Python CVEs in frozen repo; runaway API spend during multi-round compile loops; false sense of security against logic bugs.

### Strategic Takeaways

* Treat archived `oss-fuzz-gen` `v1.0` strictly as an optional external batch CI reference for non-Rust `OSS-Fuzz` targets.
* Never rely on fuzzing alone; combine it with `Cedar` policy tests, `ast-grep-core` Tier 0 rules, and `srx-oracle`.

---

## Competitive Positioning and TCO

| Dimension | `OSS-Fuzz-Gen` (`Apache-2.0`, `ARCHIVED`) | Manual `OSS-Fuzz` harnesses | `srx-verify` (`cargo-fuzz`/`bolero`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + API tokens) | `$0` (high eng hours) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Maintenance Status** | `ARCHIVED` (`2026-11-10`) | Active | Active first-party | Zero archived gate |
| **Idle / Image Footprint** | Multi-GB `OSS-Fuzz` `Docker` | Multi-GB `OSS-Fuzz` `Docker` | Native Rust toolchain | Zero Docker locally |
| **Defect Classes** | Crashes, memory/UB | Crashes, memory/UB | Crashes + `Cedar` + logic | Multi-layer gates |
| **Sharbh Status** | External batch CI `Interop` | Companion external CI | Built-in Rust inner loop | Cached by AST/spec |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **C/C++ Security Eng** | Bootstrap `OSS-Fuzz` targets. | Manual harness writing is slow. | Low; run pinned `v1.0` in CI. | Isolated Tier 1/2 batch CI. |
| **Rust Crate Author** | Hit edge-case panics locally. | `Docker` + `OSS-Fuzz` stalls laptop. | Zero; native `cargo-fuzz`. | `srx-verify` cached loop. |
| **AppSec Lead** | Catch auth and logic flaws. | Fuzzers miss `IDOR` / policy bugs. | Low; layer policy tests. | `Cedar` + `srx-oracle` gates. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Stale/poisoned base `Docker` image. | Digest pinning in CI. | Audit underlying `OSS-Fuzz` digests. |
| **Tampering** | Generated harness modifies repo files. | Isolated `Docker` container. | Mount source read-only in runner. |
| **Repudiation** | Unrecorded LLM harness provenance. | Saved experiment reports. | Hash generated drivers in `VerificationEnvelope`. |
| **Information Disclosure** | Proprietary code sent to cloud LLM. | Provider config. | Enforce `Airgap-Local` or redaction proxy. |
| **Denial of Service** | Infinite compile/refine loop burns tokens. | Round count caps. | Set hard token/wall-clock CI caps. |
| **Elevation of Privilege** | Vulnerable Python dep in archived repo. | Read-only Tier 1/2 container. | Never run unsandboxed on dev host. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched CVE in archived deps** | High | Medium | CI container compromise | SBOM / container scan | Isolate runner; migrate to active tooling. |
| **Spurious harness crash noise** | Low | High | Wasted triage hours | Crash precondition filter | Require reproducer minimization before filing. |
| **Multi-round token overrun** | Medium | High | Unexpected CI API bill | Budget cap telemetry | Cap refinement rounds strictly. |
| **False confidence on auth bugs** | High | Medium | Missed `IDOR`/policy flaws | Security review audit | Pair fuzzing with `Cedar` + `srx-oracle`. |
| **Heavy image slows CI queue** | Low | High | Delayed batch results | CI duration metric | Cache base images; run nightly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security researchers and open-source C/C++/Java maintainers who run continuous `OSS-Fuzz` or `ClusterFuzzLite` pipelines in batch CI. |
| **Positioning & Messaging** | Positions as Google's `Apache-2.0` closed-loop fuzz-harness generator pairing `Fuzz Introspector` coverage gaps with compiler-verified LLM refinement. |
| **Distribution & Acquisition Channels** | Distributed historically via `google/oss-fuzz-gen` (`v1.0`, `1,455` stars) and `google.github.io/oss-fuzz-gen`, now frozen read-only (`ARCHIVED`, `2026-11-10`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source scripts requiring external `OSS-Fuzz` `Docker` builders and user-paid `OpenAI`, `Anthropic`, or `Google GenAI` tokens (`Undisclosed` benchmark spend). |
| **Sales Motion & Adoption Loop** | Research-to-CI batch loop: pull `Fuzz Introspector` reports, synthesize polyglot drivers inside `Docker`, triage crashes, and emit `build.sh` plus `project.yaml`. |
| **Ecosystem, Partnerships & Moats** | Tight integration with Google `OSS-Fuzz`, `ClusterFuzzLite`, `ASan`/`UBSan`, and multi-language benchmark suites creates strong reference value. |
| **Retention, Expansion & Risks** | Upstream archive freeze (`2026-11-10`), multi-GB `Docker` images (`Unmeasured` GB), frozen Python CVEs (`Undisclosed`), and missed `IDOR`/logic bugs block active growth. |

### Sharbh Counter-GTM Playbook

* Position pinned `oss-fuzz-gen` `v1.0` strictly as an optional external batch CI `Interop` bridge (`FF-SEC-004`, `ADR-0006`) inside isolated Tier 1/2 runners for non-Rust `OSS-Fuzz` targets.
* Route day-to-day developer workflows straight into native pure-Rust `srx-verify` over `cargo-fuzz` and `bolero` (`ADR-0002`, `ADR-0003`), cached by `(ast_hash, spec_hash)` with zero `Docker` images.
* Keep archived Python code outside `srxd` and Sharbh's `Apache-2.0` core (`ADR-0001`), pairing native fuzzing with `Cedar` policy tests, `ast-grep-core` rules, and `srx-oracle` (`ADR-0004`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reference `Apache-2.0` design proving compiler and coverage feedback sharply improves LLM-synthesized fuzz harnesses over one-shot prompting.
* Aligns directly with `OSS-Fuzz` and `ClusterFuzzLite` artifacts (`build.sh`, `project.yaml`, `ASan`/`UBSan`) for multi-language C/C++/Java CI pipelines.
* Uses `Fuzz Introspector` coverage gaps to prioritize under-tested entrypoints.

### How Sharbh Outperforms or Uses It

* **Optional external batch CI `Interop`:** Never bundled into Sharbh release archives (Section 17.2). External CI runners may invoke pinned `v1.0` `oss-fuzz-gen` snapshots strictly inside isolated Tier 1/2 sandboxes for multi-language `OSS-Fuzz` targets (`ADR-0001`, `ADR-0006`, `FF-SEC-004`).
* **Native Rust inner loop:** Reimplements the generate, compile, coverage, and refine pattern directly in pure-Rust `srx-verify` over `cargo-fuzz` and `bolero`, caching harnesses and coverage deltas keyed by `(ast_hash, spec_hash)` (`ADR-0002`, `ADR-0003`).
* **Broadened security gates:** Combines fuzzing with `Cedar` policy tests, `ast-grep-core` Tier 0 rules, and `srx-oracle` verification to catch logic and authorization bugs fuzzers miss (`ADR-0004`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Python or `OSS-Fuzz` `Docker` orchestration embedded inside `srxd`.
* No reliance on an archived repository as a mandatory security gate.
* No assumption that fuzzing crash freedom proves authorization or business-logic correctness.

---

## Primary Sources

* [google/oss-fuzz-gen archived GitHub repository](https://github.com/google/oss-fuzz-gen)
* [OSS-Fuzz-Gen documentation](https://google.github.io/oss-fuzz-gen/)
* [Google OSS-Fuzz repository](https://github.com/google/oss-fuzz)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
