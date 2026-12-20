# OSS-Fuzz-Gen

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [google/oss-fuzz-gen](https://github.com/google/oss-fuzz-gen)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** + Docker / OSS-Fuzz build toolchains
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OSS-Fuzz-Gen** (`google/oss-fuzz-gen`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/oss-fuzz-gen` | SPDX `Apache-2.0` | release `v1.0` | stars `1,455` | pushed `2026-11-10` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OSS-Fuzz-Gen uses LLMs inside a closed **generate -> compile -> run -> measure coverage -> refine** loop to synthesize fuzzing harnesses for C/C++, Java, Python, and Rust repositories against OSS-Fuzz Docker environments.

* **Compiler & coverage feedback:** Rejects uncompilable harnesses automatically and feeds line/branch coverage reports back into subsequent generation rounds.
* **OSS-Fuzz compatibility:** Targets standard OSS-Fuzz project definitions and benchmark suites for batch CI runs.

---

## Architectural Trade-offs & Limitations

* **Heavy Docker/OSS-Fuzz footprint:** Requires full container toolchains unsuitable for interactive local editor workflows.
* **Narrow vulnerability class:** Synthesizes fuzz harnesses (memory corruption, panics, crashes) rather than business-logic, authz, or IDOR defects.
* **Python orchestration runtime:** Sits outside Sharbh's pure-Rust workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 closed-loop benchmark showing that compiler and coverage feedback markedly improves LLM-generated fuzz targets over one-shot prompting.

### How Sharbh Outperforms or Uses It
* **Optional external batch CI `Interop`:** Never bundled into Sharbh's release archive (Section 17.2). Invoked out-of-process in CI or isolated Tier 1/2 sandboxes for multi-language OSS-Fuzz-compatible targets.
* **Native Rust inner loop:** For Rust workspaces, Sharbh adapts the same `generate -> compile -> coverage` loop natively in `srx-verify` over `cargo-fuzz` and `bolero`, storing generated harnesses and coverage deltas keyed by `(ast_hash, spec_hash)`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python or OSS-Fuzz Docker orchestration into `srxd`.
* Never treats fuzzing coverage alone as sufficient assurance against authorization or logic flaws.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
