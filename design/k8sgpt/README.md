# `k8sgpt` (`k8sgpt-ai/k8sgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [k8sgpt-ai/k8sgpt](https://github.com/k8sgpt-ai/k8sgpt)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** (Cobra, Viper; CLI and Kubernetes operator)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k8sgpt`** (`k8sgpt-ai/k8sgpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8sgpt-ai/k8sgpt` | SPDX `Apache-2.0` | release `v0.4.41` | stars `8,403` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`k8sgpt` executes **deterministic Go analyzers first** against Kubernetes resources to pinpoint concrete misconfigurations, then optionally sends anonymized findings to an LLM for explanation and remediation advice.

---

## Architectural Trade-offs & Limitations

* **Kubernetes-specific Go binary:** Narrow domain outside Sharbh's core Rust workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Deterministic-analyzer-before-LLM** pattern keeps token spend minimal, latency low, and findings grounded in real resource checks rather than raw log dumps.

### How Sharbh Outperforms or Uses It
* **External CLI/MCP SRE tool (`Interop`)** for Kubernetes diagnostics, **plus pattern adoption across Sharbh**: Sharbh applies the exact deterministic-first rule in `srx-verify` (Tier 0 `ast-grep-core` + compiler/linter diagnostics before invoking Goldfish LLM reviewers) and redacts secrets before any diagnostic leaves `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Go cluster binaries into `srxd` or sends raw unredacted cluster manifests straight to LLMs.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
