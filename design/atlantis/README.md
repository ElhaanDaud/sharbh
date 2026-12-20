# Team Atlanta Atlantis

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Team Atlanta Atlantis (AIxCC)](https://aicyberchallenge.com)
* **Access & License:** **Unspecified / mixed custom research licenses** across competition sub-repositories
* **Language / Stack:** **C / C++ / Python** (DARPA AIxCC-winning multi-language CRS)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Atlantis** (`Team-Atlanta/aixcc-*-atlantis`)

---

## Core Concepts & Technical Mechanisms

Atlantis is Team Atlanta's DARPA AIxCC-winning multi-language Cyber Reasoning System combining fuzzing, symbolic/static analysis, and LLM patch synthesis across cluster infrastructure.

---

## Architectural Trade-offs & Limitations

* **Ambiguous/mixed licensing:** Lacks a uniform permissive open-source license across sub-repositories, failing Sharbh's clean-room license boundary.
* **Cluster-only footprint:** Engineered for competition cloud clusters rather than local-first macOS/Linux developer workstations.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated combining fuzzing, symbolic/static analysis, and LLM patch synthesis on large multi-language competition targets.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Zero code reuse, vendoring, or bundling.
* Sharbh builds its local-first security verification stack cleanly in `MIT` Rust (`srx-verify` + `srx-oracle` + `z3`/`bolero`/`cargo-fuzz`/`ast-grep-core`), bursting optionally via `srx-cluster`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never ingests repositories with ambiguous or mixed non-OSI licensing.
* Never binds desktop ADE security checks to AIxCC cluster harnesses.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
