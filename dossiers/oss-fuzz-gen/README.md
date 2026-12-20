# OSS-Fuzz-Gen

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/oss-fuzz-gen](https://github.com/google/oss-fuzz-gen)
* **Access & License:** Open-source, **Apache-2.0** *(archived read-only upstream; snapshot `v1.0`, pushed `2026-11-10`)*
* **Language / Stack:** Python orchestration, `Docker` / `OSS-Fuzz` build environments, `Fuzz Introspector` coverage feedback, `ClusterFuzzLite` outputs, multi-provider LLM APIs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OSS-Fuzz-Gen** (`google/oss-fuzz-gen`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/oss-fuzz-gen` | SPDX `Apache-2.0` | release `v1.0` | stars `1,455` | pushed `2026-11-10` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OSS-Fuzz-Gen (`v1.0`, now `ARCHIVED` on GitHub) is Google's `Apache-2.0` LLM-driven fuzz-harness generator. It replaces one-shot prompt generation with a closed **generate -> compile -> run -> measure coverage -> refine** loop executed against `OSS-Fuzz` `Docker` environments.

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

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Python CLI scripts orchestrating LLM generation, `Docker` builds, and coverage evaluation (`v1.0` archived). |
| TUI | None | Batch CI stdout logs and HTML/JSON experiment reports. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | Batch CI tool only; no editor extension. |
| Web | Partial | Emits static HTML experiment/coverage reports; no interactive live web service. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Container dependency:** Requires `Docker` plus `OSS-Fuzz` base builder images and sanitizer toolchains on Linux hosts.
* **Provider credentials:** Reads LLM API keys from host env vars; CI jobs should pin budgets carefully because multi-round compile/refine loops multiply token consumption.
* **Archived maintenance note:** Because `google/oss-fuzz-gen` is archived at `v1.0`, teams relying on it should pin snapshots and monitor security advisories inside underlying `OSS-Fuzz` / `ClusterFuzzLite` images.
* **Native Rust alternative:** For Rust crates, `cargo-fuzz` + `bolero` inside `srx-verify` achieve fast local coverage feedback with zero `Docker`/`OSS-Fuzz` image bloat.

---

## Architecture

```mermaid
flowchart LR
  Intro["Fuzz Introspector (Coverage Gaps)"] --> Gen["LLM Harness Generator (Python, v1.0)"]
  Gen --> Build["OSS-Fuzz Docker Build + Sanitizer Compile"]
  Build --> Run["Fuzz Execution + Coverage Capture"]
  Run --> Filter["Crash Validation and False-Positive Filter"]
  Filter --> Out["ClusterFuzzLite / OSS-Fuzz Targets"]
  Run --> Gen
```

* Closing the feedback loop around compiler diagnostics and branch coverage markedly outperforms one-shot LLM fuzz target generation.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,455` GitHub stars, release `v1.0`, pushed `2026-11-10`, status `ARCHIVED`, license `Apache-2.0`.
* **Operational weight:** Full `Docker` + `OSS-Fuzz` toolchain targets batch CI servers rather than local developer laptops.
* **Benchmark note:** Sharbh contains no internal run comparing archived `oss-fuzz-gen` `v1.0` coverage lift against `srx-verify` Rust harness loops.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived upstream repo:** Frozen at `v1.0` after `2026-11-10`, meaning no further model adapter updates, bug fixes, or Python dependency patches arrive upstream.
* **Heavy `Docker` + `OSS-Fuzz` footprint:** Pulling gigabytes of language builder images conflicts with fast interactive desktop ADE workflows.
* **Blind to logic and auth bugs:** Synthesized fuzzers detect crashes, panics, and memory corruption—missing `IDOR`, `Cedar` policy bypasses, or domain logic errors.
* **False-positive harness crashes:** Generated drivers that violate internal API preconditions trigger spurious crashes requiring triage.
* **Python orchestration outside Rust:** Sits outside Sharbh's pure-Rust workspace and adds external API token cost on multi-round loops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reference `Apache-2.0` design proving compiler and coverage feedback sharply improves LLM-synthesized fuzz harnesses over one-shot prompting.
* Aligns directly with `OSS-Fuzz` and `ClusterFuzzLite` artifacts (`build.sh`, `project.yaml`, `ASan`/`UBSan`) for multi-language C/C++/Java CI pipelines.
* Integrates `Fuzz Introspector` coverage gaps to prioritize under-tested entrypoints.

### How Sharbh Outperforms or Uses It
* **Optional external batch CI `Interop`:** Never bundled into Sharbh release archives (Section 17.2). External CI runners may invoke pinned `v1.0` `oss-fuzz-gen` snapshots strictly inside isolated Tier 1/2 sandboxes for multi-language `OSS-Fuzz` targets.
* **Native Rust inner loop:** Reimplements the `generate -> compile -> coverage -> refine` pattern directly in pure-Rust `srx-verify` over `cargo-fuzz` and `bolero`, caching harnesses and coverage deltas keyed by `(ast_hash, spec_hash)`.
* **Broadened security gates:** Combines fuzzing with `Cedar` policy tests, `ast-grep-core` Tier 0 rules, and `srx-oracle` verification to catch logic and authorization bugs fuzzers miss.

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
