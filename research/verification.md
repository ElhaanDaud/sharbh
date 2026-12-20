# Formal Verification, Rust, and Proof Assistants

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-verify, Z3, Verus, Lean 4`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Work spans verified Rust kernel harnesses (`CuVerFlo`), `Verus` repair loops (`VeruSteer`), `Lean 4` metatheory, and hardened model checkers.

Sharbh pairs cached 3-tier verification lanes with `Z3`, `Miri`, `Verus`, `Lean 4`, and permanent `bolero`/`proptest` counterexample seeds.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2612.29125v1`](https://arxiv.org/abs/2612.29125v1) | 2026-12-17 | CuVerFlo: An Agentic Harness for Generating Formally Verified Rust CUDA Kernels | Mahadi Hasan, Anamul Hoque Emtiaj, Xiayan Ji et al. | [Abstract](https://arxiv.org/abs/2612.29125v1) / [PDF](https://arxiv.org/pdf/2612.29125v1) |
| [`2612.24169v1`](https://arxiv.org/abs/2612.24169v1) | 2026-12-15 | PL-Bench: Can LLM Agents Construct Mechanized Proofs of Type System Metatheory? | Zihao Zhang, Yi Fang, Siyuan He et al. | [Abstract](https://arxiv.org/abs/2612.24169v1) / [PDF](https://arxiv.org/pdf/2612.24169v1) |
| [`2612.18321v1`](https://arxiv.org/abs/2612.18321v1) | 2026-12-11 | How Humans Could Tame AI Agents: Contract-Based, Ontology-Grounded and Verifiable Governance of LLM Agents | Yannis Tzitzikas, Grigorios Tsagkatakis | [Abstract](https://arxiv.org/abs/2612.18321v1) / [PDF](https://arxiv.org/pdf/2612.18321v1) |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | 2026-12-03 | Who Checks the Model Checkers: Hardened Testing of TLA+ Tools | Igor Konnov | [Abstract](https://arxiv.org/abs/2612.06013v1) / [PDF](https://arxiv.org/pdf/2612.06013v1) |
| [`2611.36857v3`](https://arxiv.org/abs/2611.36857v3) | 2026-11-27 | QiMeng-TheoremV: Agentic Theorem Proving with Speculated IRs for Large-Scale RTL Formal Verification | Chenrui Cao, Chongxiao Li, Yutong Wu et al. | [Abstract](https://arxiv.org/abs/2611.36857v3) / [PDF](https://arxiv.org/pdf/2611.36857v3) |
| [`2611.26221v1`](https://arxiv.org/abs/2611.26221v1) | 2026-11-19 | Sightline: Calibrated Data-Flow Summaries for LLM-Integrated Applications | Zihao Xu, Yuekang Li, Ruitao Feng et al. | [Abstract](https://arxiv.org/abs/2611.26221v1) / [PDF](https://arxiv.org/pdf/2611.26221v1) |
| [`2610.41536v3`](https://arxiv.org/abs/2610.41536v3) | 2026-10-30 | DAPS: Dependency-Aware Premise Selection for LLM Theorem Proving | Zixuan Chen, Wenyuan Jiang, Junling Wang et al. | [Abstract](https://arxiv.org/abs/2610.41536v3) / [PDF](https://arxiv.org/pdf/2610.41536v3) |
| [`2610.29755v1`](https://arxiv.org/abs/2610.29755v1) | 2026-10-21 | VeruSteer: Learning What to Repair Next in Verus | Chao Jiang, Ding Wang, Chaohua Yang et al. | [Abstract](https://arxiv.org/abs/2610.29755v1) / [PDF](https://arxiv.org/pdf/2610.29755v1) |

## Short Notes

* **[`2612.29125v1`](https://arxiv.org/abs/2612.29125v1) (CuVerFlo: An Agentic Harness for Generating Formally Verified Rust CUDA Kernels):** Rust is increasingly used to develop CUDA kernels.
* **[`2612.24169v1`](https://arxiv.org/abs/2612.24169v1) (PL-Bench: Can LLM Agents Construct Mechanized Proofs of Type System Metatheory?):** Large language model (LLM) agents can assist mathematical research, but their ability to prove theorems about programming language type systems is less.
* **[`2612.18321v1`](https://arxiv.org/abs/2612.18321v1) (How Humans Could Tame AI Agents: Contract-Based, Ontology-Grounded and Verifiable Governance of LLM Agents):** LLM agents increasingly act in the world: they call APIs, move money, change code and send messages.
* **[`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) (Who Checks the Model Checkers: Hardened Testing of TLA+ Tools):** In 2026, frontier AI tools have adopted the TLA+ trifecta (TLC, Apalache, and TLAPS) for protocol verification, alongside Lean 4.
* **[`2611.36857v3`](https://arxiv.org/abs/2611.36857v3) (QiMeng-TheoremV: Agentic Theorem Proving with Speculated IRs for Large-Scale RTL Formal Verification):** As LLMs speed up automated Register-Transfer Level (RTL) code generation, verifying that generated designs meet their specifications has become a key bottleneck.
* **[`2611.26221v1`](https://arxiv.org/abs/2611.26221v1) (Sightline: Calibrated Data-Flow Summaries for LLM-Integrated Applications):** Programs increasingly call large language models (LLMs), filling prompt placeholders with program values and consuming the output.
* **[`2610.41536v3`](https://arxiv.org/abs/2610.41536v3) (DAPS: Dependency-Aware Premise Selection for LLM Theorem Proving):** LLM-based theorem proving in Lean 4 has advanced rapidly, but provers are difficult to use newly contributed lemmas, because retrieval skews toward.
* **[`2610.29755v1`](https://arxiv.org/abs/2610.29755v1) (VeruSteer: Learning What to Repair Next in Verus):** LLM-based verification systems repair Rust proofs by revising programs in response to Verus diagnostics.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
