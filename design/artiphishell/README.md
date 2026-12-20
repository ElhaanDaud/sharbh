# Shellphish Artiphishell

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [shellphish/artiphishell](https://github.com/shellphish/artiphishell)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python / C / **Kubernetes** microservices (DARPA AIxCC finalist Cyber Reasoning System)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Shellphish Artiphishell** (`shellphish/artiphishell`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `shellphish/artiphishell` | SPDX `MIT` | release `Semi-Finals` | stars `143` | pushed `2025-08-27` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Artiphishell is an MIT-licensed Cyber Reasoning System (CRS) built for DARPA AIxCC that orchestrates heterogeneous fuzzers, static analyzers, and LLM patchers into an automated **Proof-of-Vulnerability (PoV) -> patch -> regression-verify** pipeline over Kubernetes microservices.

* **Staged CRS pipeline:** Separates crash discovery (fuzzing + static triage) from root-cause localization, candidate patch synthesis, and PoV replay verification.
* **Modular microservice graph:** Lets independent discovery/patching workers scale horizontally across cluster nodes.

---

## Architectural Trade-offs & Limitations

* **Kubernetes cluster tax:** Designed for multi-node DARPA competition clusters rather than a single-developer laptop (`<50 MB` idle `srxd`).
* **Python/C orchestration complexity:** Heavy microservice glue and container overhead slow down local edit-verify feedback loops.
* **No ADE/worktree UX:** Lacks interactive diff review, `ChangeId` provenance, or lightweight local Tier 0/1 lanes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* MIT-licensed reference architecture proving that gating LLM vulnerability patches against executable PoV reproducers prevents speculative, non-working fixes.

### How Sharbh Outperforms or Uses It
* **Clean-room pure-Rust local PoV-to-patch lanes in `srx-verify` + `srx-oracle`:**
  * Orchestrates `cargo-fuzz`, `bolero`, and `proptest` reproducers directly on local CoW worktrees with zero Kubernetes requirement.
  * When a team genuinely needs cluster burst capacity, Sharbh offloads Tier 2 fuzz campaigns cleanly through the lazily spawned `srx-cluster` (`kube-rs`) rather than baking K8s microservices into the core IDE.
  * Records every PoV crash signature, patch hash, and re-verification receipt inside `srx-oracle.db` and `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Kubernetes or microservice clusters for solo local vulnerability verification.
* Never accepts LLM-authored security patches without replaying the original PoV reproducer and regression suite.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
