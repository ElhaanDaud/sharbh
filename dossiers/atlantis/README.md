# Team Atlanta Atlantis (DARPA AIxCC)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [DARPA AI Cyber Challenge (AIxCC)](https://aicyberchallenge.com) | [Team Atlanta](https://team-atlanta.github.io)
* **Access & License:** **Unspecified / mixed custom research licenses** across competition sub-repositories (`Team-Atlanta/aixcc-*-atlantis`; fails Sharbh strict `Cargo.toml` OSI allowlist)
* **Language / Stack:** **C / C++ / Python** distributed multi-language Cyber Reasoning System (`CRS`) combining fuzzing, symbolic/static analysis, and LLM patch synthesis on cluster infrastructure
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Atlantis** (`Team-Atlanta/aixcc-*-atlantis`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `Team-Atlanta/aixcc-*-atlantis` (DARPA AIxCC winner) | license `Mixed/Unspecified` (Disqualified) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Headless competition scripts drive fuzzing campaigns, crash triage, and patch submission. |
| **TUI** | None | Batch cluster orchestrator with zero interactive terminal UI. |
| **Desktop GUI** | None | No workstation GUI ships. |
| **IDE** | None | Operates outside developer editor workflows. |
| **Web** | None | Competition scoring dashboards belong to AIxCC organizers, not Atlantis itself. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Competition CRS pipeline:** Chains coverage-guided fuzzers, directed symbolic/static analysis, crash deduplication, and multi-model LLM patch synthesis against real-world C/C++/Java open-source benchmarks.
* **Sub-repository sprawl (`aixcc-*-atlantis`):** Distributes separate research components with inconsistent or unspecified custom licenses rather than one cohesive permissive SPDX tree.
* **Disqualification rationale:** Fails Sharbh's clean-room license boundary (ambiguous/mixed non-OSI licensing) and assumes cloud-cluster compute incompatible with solo macOS/Linux laptops.
* **Name disambiguation:** Unrelated to HashiCorp Terraform PR automation (`runatlantis/atlantis`).

---

## Core Concepts and Technical Mechanisms

* **Hybrid fuzz + static + LLM CRS:** Pairs deterministic bug-finding engines (fuzzers and static analyzers) with LLM patch synthesis and automated PoV (Proof of Vulnerability) verification.
* **Crash-to-patch closed loop:** Validates synthesized patches by re-running the triggering PoV exploit and regression test suites before submission.
* **Multi-language target coverage:** Coordinates language-specific analyzers and build wrappers inside distributed cluster workers.

```mermaid
flowchart LR
    Target["Multi-Language Source Repo (C / C++ / Java)"] --> Fuzz["Cluster Fuzzers + Static Analysis"]
    Fuzz --> Pov["Triggering Crash / PoV"]
    Pov --> Synth["LLM Patch Synthesis"]
    Synth --> Verify["Re-Run PoV + Regression Suite"]
    Verify --> Out["Verified Patch Submission"]
```

---

## Empirical Metrics and Benchmarks

* **DARPA AIxCC result:** Won the DARPA AI Cyber Challenge competition on automated vulnerability discovery and patching (`aicyberchallenge.com`).
* **Local workstation feasibility:** Cluster-scale fuzzing and symbolic execution exceed solo laptop RAM/CPU budgets (`Unmeasured` minimal-node footprint).
* **License audit coverage:** `0%` eligible for direct crate or source reuse due to mixed/unspecified SPDX headers.

---

## Security Posture, CVEs, and User Pain Points

* **Ambiguous / mixed license risk:** Vendoring or copying code from sub-repositories lacking uniform permissive OSI licenses exposes downstream `MIT` projects to copyright ambiguity.
* **Heavy C/C++/Python attack surface:** Research harnesses execute untrusted PoV inputs and build scripts requiring dedicated isolated clusters.
* **Competition tuning bias:** Optimized for AIxCC scoring APIs and ephemeral challenge targets rather than continuous developer ADE loops.
* **Zero Windows/macOS parity:** Assumes Linux container clusters with large core counts.

---

## Architectural Trade-offs and Limitations

* **Non-permissive research packaging:** Blocks direct code reuse inside Sharbh.
* **Cluster-only economics:** Too heavy for synchronous `<200 ms` local inner-loop verification.
* **No IDE/VCS integration:** Lacks `ropey` editing, `ChangeId` provenance, or sequential Refinery merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated combining fuzzing, static/symbolic analysis, and LLM patch synthesis with PoV-based regression checks on large multi-language codebases.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Zero code reuse, vendoring, or bundling from `Team-Atlanta/aixcc-*-atlantis` due to ambiguous/mixed research licensing (`ADR-0001`, `ADR-0006`).
* **Clean-room pure-Rust verification (`srx-verify` + `srx-oracle`):** Rebuilds the deterministic fuzz-plus-static-plus-patch loop cleanly using allowlisted permissive crates and tools (`z3`, `bolero`, `cargo-fuzz`, `ast-grep-core`), bursting heavy campaigns optionally through `srx-cluster` (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-VRF-003`).
* **Workstation-first feedback:** Delivers fast `VerifyLane 0` checks locally in `<200 ms` before escalating to background fuzzing or blind-holdout oracles (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never ingest, vendor, or copy code from repositories with ambiguous or mixed non-OSI licensing.
* Never require distributed AIxCC cluster harnesses for routine local security checks.
* Never confuse DARPA competition CRS tooling with local developer ADE ergonomics.

---

## Primary Sources

* [DARPA AI Cyber Challenge (AIxCC)](https://aicyberchallenge.com)
* [Team Atlanta Official Site](https://team-atlanta.github.io)
* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)

---

## Cross-References

* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)
* [Google Big Sleep / XBOW Dossier](../big-sleep-xbow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
