# Coding Agents and ADE Benchmarks

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-agent, srx-oracle, ADEMark`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

SWE-bench variants reveal test overfitting, weak validation, and continual-learning gaps in coding agents.

Sharbh isolates blind holdout tests inside `srx-oracle`, runs `two-halves` liveness checks, and tracks wrapper overhead with `ADEMark`.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | 2026-09-08 | SWE-Bench Pro Verified: A Reliable Benchmark for Software Engineering Agents | Pujun Zheng, Zixin Shang, Shufan Jiang et al. | [Abstract](https://arxiv.org/abs/2609.08149v3) / [PDF](https://arxiv.org/pdf/2609.08149v3) |
| [`2507.00014v1`](https://arxiv.org/abs/2507.00014v1) | 2025-06-13 | SWE-Bench-CL: Continual Learning for Coding Agents | Thomas Joshi, Shayan Chowdhury, Fatih Uysal | [Abstract](https://arxiv.org/abs/2507.00014v1) / [PDF](https://arxiv.org/pdf/2507.00014v1) |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | 2025-06-10 | UTBoost: Rigorous Evaluation of Coding Agents on SWE-Bench | Boxi Yu, Yuxuan Zhu, Pinjia He et al. | [Abstract](https://arxiv.org/abs/2506.09289v1) / [PDF](https://arxiv.org/pdf/2506.09289v1) |
| [`2608.19799v2`](https://arxiv.org/abs/2608.19799v2) | 2026-08-20 | SWE-bench Science: Can Coding Agents Resolve Engineering Tasks in Science? | Zhipeng Xu, Jiahao Lu, Yining Zheng et al. | [Abstract](https://arxiv.org/abs/2608.19799v2) / [PDF](https://arxiv.org/pdf/2608.19799v2) |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | 2025-05-29 | SWE-bench Goes Live! | Linghao Zhang, Shilin He, Chaoyun Zhang et al. | [Abstract](https://arxiv.org/abs/2505.23419v2) / [PDF](https://arxiv.org/pdf/2505.23419v2) |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | 2025-11-20 | Investigating Test Overfitting on SWE-bench | Toufique Ahmed, Jatin Ganhotra, Avraham Shinnar et al. | [Abstract](https://arxiv.org/abs/2511.16858v3) / [PDF](https://arxiv.org/pdf/2511.16858v3) |
| [`2410.06992v2`](https://arxiv.org/abs/2410.06992v2) | 2024-10-09 | SWE-Bench+: Enhanced Coding Benchmark for LLMs | Reem Aleithan, Haoran Xue, Mohammad Mahdi Mohajer et al. | [Abstract](https://arxiv.org/abs/2410.06992v2) / [PDF](https://arxiv.org/pdf/2410.06992v2) |
| [`2503.18455v1`](https://arxiv.org/abs/2503.18455v1) | 2025-03-24 | SEAlign: Alignment Training for Software Engineering Agent | Kechi Zhang, Huangzhao Zhang, Ge Li et al. | [Abstract](https://arxiv.org/abs/2503.18455v1) / [PDF](https://arxiv.org/pdf/2503.18455v1) |

## Short Notes

* **[`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) (SWE-Bench Pro Verified: A Reliable Benchmark for Software Engineering Agents):** SWE-Bench Pro has emerged as a standard benchmark for evaluating software engineering agents on challenging repository-level tasks.
* **[`2507.00014v1`](https://arxiv.org/abs/2507.00014v1) (SWE-Bench-CL: Continual Learning for Coding Agents):** Large Language Models (LLMs) have achieved impressive results on static code-generation benchmarks, but real-world software development unfolds as a continuous stream of.
* **[`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) (UTBoost: Rigorous Evaluation of Coding Agents on SWE-Bench):** The advent of Large Language Models (LLMs) has spurred the development of coding agents for real-world code generation.
* **[`2608.19799v2`](https://arxiv.org/abs/2608.19799v2) (SWE-bench Science: Can Coding Agents Resolve Engineering Tasks in Science?):** Software increasingly functions as part of the scientific instrument itself, making failures in scientific code capable of compromising not only program behavior.
* **[`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) (SWE-bench Goes Live!):** The issue-resolving task, where a model generates patches to fix real-world bugs, has emerged as a critical benchmark for evaluating the capabilities.
* **[`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) (Investigating Test Overfitting on SWE-bench):** Tests can be useful towards resolving issues on code repositories.
* **[`2410.06992v2`](https://arxiv.org/abs/2410.06992v2) (SWE-Bench+: Enhanced Coding Benchmark for LLMs):** Large Language Models (LLMs) in Software Engineering (SE) can offer assistance for coding.
* **[`2503.18455v1`](https://arxiv.org/abs/2503.18455v1) (SEAlign: Alignment Training for Software Engineering Agent):** Recent advances in code generation models have demonstrated impressive capabilities in automating software development tasks, yet these models still struggle in real-world.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
