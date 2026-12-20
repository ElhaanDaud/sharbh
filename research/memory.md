# Agent Memory and Code Indexing

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-index, srx-kernel.db, adebench`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Studies diagnose single-pass context loss, semantic memory evolution, inference-friendly memory caches, and fact-forgetting re-derivation routes.

Sharbh stores event-timestamped memory in `srx-kernel.db`, builds SCIP/FTS5/`sqlite-vec` subgraphs, compacts logs via CAS, and tests recall with `adebench`.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2612.26821v1`](https://arxiv.org/abs/2612.26821v1) | 2026-12-16 | Triptych: Benchmarking LLM Agents on RTL Bugs with Linked Root Causes, Assertions, and Stimuli | Yinshuai Li, Jinyan Xu, Liangwei Qiu et al. | [Abstract](https://arxiv.org/abs/2612.26821v1) / [PDF](https://arxiv.org/pdf/2612.26821v1) |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | 2026-12-16 | Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm | Shaomin Zhu, Chunrong Fang | [Abstract](https://arxiv.org/abs/2612.25996v1) / [PDF](https://arxiv.org/pdf/2612.25996v1) |
| [`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) | 2026-12-14 | From Retrieval to Prompt Construction: Diagnosing Information Loss in Single-Pass Bug Fixing | Asma Ben Ali, Romain Robbes, Thomas Degueule | [Abstract](https://arxiv.org/abs/2612.21797v1) / [PDF](https://arxiv.org/pdf/2612.21797v1) |
| [`2612.21492v1`](https://arxiv.org/abs/2612.21492v1) | 2026-12-14 | Uproot: Black-Box Discovery of Re-Derivation Routes for Fact Forgetting in LLM Agent Memory | Muhammad Salman Al Farisi, Tian Huat Tan | [Abstract](https://arxiv.org/abs/2612.21492v1) / [PDF](https://arxiv.org/pdf/2612.21492v1) |
| [`2612.18102v1`](https://arxiv.org/abs/2612.18102v1) | 2026-12-11 | CyberPlayground: A Controllable Benchmark for Repository-Level Agentic Vulnerability Discovery | Yiyang Chen, Longfei Chen, Junjie Li et al. | [Abstract](https://arxiv.org/abs/2612.18102v1) / [PDF](https://arxiv.org/pdf/2612.18102v1) |
| [`2612.11982v1`](https://arxiv.org/abs/2612.11982v1) | 2026-12-07 | FlashMEM: Bridging Agent Memory and Efficient LLM Inference | Huanming Shen, Mengyao Xu, Jiahao Wang et al. | [Abstract](https://arxiv.org/abs/2612.11982v1) / [PDF](https://arxiv.org/pdf/2612.11982v1) |
| [`2612.05645v1`](https://arxiv.org/abs/2612.05645v1) | 2026-12-03 | E2Mem: Learning to Evolve Agentic Memory Efficiently via Reasoning within Semantic Boundaries | Haoyue Zhang, Zeyu Liu, Jinghe Zhao et al. | [Abstract](https://arxiv.org/abs/2612.05645v1) / [PDF](https://arxiv.org/pdf/2612.05645v1) |
| [`2612.05192v1`](https://arxiv.org/abs/2612.05192v1) | 2026-12-03 | Test-Centric Code Generation: Enhancing Test Diversity, Reliability, and Utilization | Chaohang Wen, Zhao Tian, Shiqi Kuang et al. | [Abstract](https://arxiv.org/abs/2612.05192v1) / [PDF](https://arxiv.org/pdf/2612.05192v1) |

## Short Notes

* **[`2612.26821v1`](https://arxiv.org/abs/2612.26821v1) (Triptych: Benchmarking LLM Agents on RTL Bugs with Linked Root Causes, Assertions, and Stimuli):** Deploying LLM agents for RTL debugging and verification requires diagnosing which reasoning steps succeed and which fail.
* **[`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) (Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm):** Large language models (LLMs) and tool-using agents are changing software development from human-directed code production toward delegated, multi-step engineering execution.
* **[`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) (From Retrieval to Prompt Construction: Diagnosing Information Loss in Single-Pass Bug Fixing):** Repository-level bug fixing aims to generate a correct patch within the context of a specified repository.
* **[`2612.21492v1`](https://arxiv.org/abs/2612.21492v1) (Uproot: Black-Box Discovery of Re-Derivation Routes for Fact Forgetting in LLM Agent Memory):** Long-term memory is now standard for LLM agents, but current systems cannot reliably erase requested facts.
* **[`2612.18102v1`](https://arxiv.org/abs/2612.18102v1) (CyberPlayground: A Controllable Benchmark for Repository-Level Agentic Vulnerability Discovery):** LLM agents are increasingly used to audit software repositories, yet benchmarking agentic vulnerability discovery is limited by its data sources: evaluations on.
* **[`2612.11982v1`](https://arxiv.org/abs/2612.11982v1) (FlashMEM: Bridging Agent Memory and Efficient LLM Inference):** LLM agents increasingly face long-horizon tasks requiring sustained reasoning over extended interaction histories.
* **[`2612.05645v1`](https://arxiv.org/abs/2612.05645v1) (E2Mem: Learning to Evolve Agentic Memory Efficiently via Reasoning within Semantic Boundaries):** Memory-augmented LLM agents use historical experiences and contextual knowledge to support use long-horizon reasoning and interactions.
* **[`2612.05192v1`](https://arxiv.org/abs/2612.05192v1) (Test-Centric Code Generation: Enhancing Test Diversity, Reliability, and Utilization):** Large Language Models (LLMs) have made significant progress in code generation, yet the correctness of generated code remains a major challenge, particularly.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
