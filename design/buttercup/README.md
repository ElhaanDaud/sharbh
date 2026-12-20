# Trail of Bits Buttercup

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [trailofbits/buttercup](https://github.com/trailofbits/buttercup)
* **Access & License:** Open-source, **`AGPL-3.0`** *(strong copyleft)*
* **Language / Stack:** **Python / C** multi-agent + fuzzing + static analysis (DARPA AIxCC 2nd-place Cyber Reasoning System)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Buttercup** (`trailofbits/buttercup` / `afc-buttercup`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trailofbits/buttercup` | SPDX `AGPL-3.0` | release `v1.0` | stars `1,784` | pushed `2026-11-02` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Buttercup is Trail of Bits' DARPA AIxCC Cyber Reasoning System combining static analysis, fuzzers, LLM agents, PoV generation, and verified patch synthesis in an end-to-end automated pipeline.

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` copyleft license:** Directly incompatible with Sharbh's `MIT` core license boundary (`AGENTS.md` Section 1).
* **Competition cluster footprint:** Built around multi-node DARPA AIxCC infrastructure rather than a single-user local desktop ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved at DARPA AIxCC scale that pairing fuzzers with LLM patching and PoV verification discovers and fixes real vulnerabilities autonomously.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Never copied, vendored, linked, or bundled inside Sharbh.
* Sharbh designs local-first PoV-to-patch verification cleanly in pure Rust inside `srx-verify` + `srx-oracle` over `cargo-fuzz`, `bolero`, and `ast-grep-core` (see clean-room notes under `artiphishell` and `visa-vvah`).

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero `AGPL-3.0` copyleft exposure in Sharbh's codebase or release archives.
* Zero cluster-only DARPA CRS deployment overhead for local developer workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
