# SWE-smith (`SWE-bench/SWE-smith`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** + Docker repository environments
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SWE-smith** (`SWE-bench/SWE-smith`)

---

## Core Concepts & Technical Mechanisms

SWE-smith is an automated "SWE-gym" pipeline that builds reproducible Docker execution environments across 128+ repositories and synthesizes **52,000+ verifiable bug-mutation / issue task instances** for evaluating, RL-training, or fine-tuning coding agents.

---

## Architectural Trade-offs & Limitations

* **Offline Docker/disk footprint:** Dataset generation tooling unsuitable for interactive desktop IDE bundling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* MIT-licensed large-scale source of verifiable bug-fix regression tasks enabling quantitative eval and LoRA/SFT iteration.

### How Sharbh Outperforms or Uses It
* **External CI evaluation & training-gym generator (`Interop`):** Runs offline alongside Harbor/Terminal-Bench to stress-test `ade-agent-worker` and validate custom local LoRA adapters promoted from Sharbh's taint-scrubbed JSONL distillation pipeline (Section 18.1).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Docker build farms or Python dataset scripts inside Sharbh's runtime.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
