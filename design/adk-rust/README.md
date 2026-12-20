# `adk-rust` (`zavora-ai/adk-rust`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [zavora-ai/adk-rust](https://github.com/zavora-ai/adk-rust)
* **Access & License:** Core crates **Apache-2.0**; *(optional vision codec e.g. `adk-vision-sam-codec` uses non-permissive **SAM License**)*
* **Language / Stack:** **Rust** async multi-crate workspace
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`adk-rust`** (`zavora-ai/adk-rust`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zavora-ai/adk-rust` | SPDX `Apache-2.0` | release `v3.0.0` | stars `807` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`adk-rust` ports Google ADK patterns into Rust, offering typed multi-agent orchestration, workflow graphs, and session/state abstractions.

---

## Architectural Trade-offs & Limitations

* **Community-maintained & mixed optional license hazard:** Not an official Google repo; optional codecs such as `adk-vision-sam-codec` carry non-permissive **SAM License** terms requiring strict exclusion under `cargo-deny`.
* **Duplicates Sharbh kernel:** Imposes its own session/state/workflow abstractions overlapping `srx-kernel`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean Rust examples of separating deterministic workflow nodes from LLM-driven subagent nodes.

### How Sharbh Outperforms or Uses It
* **Native typed Task DAG IR inside `srx-kernel` (`Supersede`):** Implements sequential/parallel/loop/wave orchestration directly over transactional SQLite checkpoints, CoW worktrees, and `Cedar` policies—zero external workspace pull and zero SAM License exposure.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never enables or depends on non-permissive `SAM License` optional crates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
