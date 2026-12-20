# Multi-Agent Orchestration and Review

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-kernel, Refinery, EGM`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Recent papers formalize spec-driven agent engineering, structured coordination, executable workflow arenas, and migration pipelines.

Sharbh compiles specs into one deterministic SQLite Task DAG IR with single-active-lease claiming, `EGM` cold review, and Refinery merge gates.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | 2026-12-16 | Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm | Shaomin Zhu, Chunrong Fang | [Abstract](https://arxiv.org/abs/2612.25996v1) / [PDF](https://arxiv.org/pdf/2612.25996v1) |
| [`2612.03700v1`](https://arxiv.org/abs/2612.03700v1) | 2026-12-02 | Secure-Miner: Improving Secure Code Generation for LLMs by Mining Secure Coding Practices | Junjie Li, Jinqiu Yang | [Abstract](https://arxiv.org/abs/2612.03700v1) / [PDF](https://arxiv.org/pdf/2612.03700v1) |
| [`2611.39246v1`](https://arxiv.org/abs/2611.39246v1) | 2026-11-29 | Screen2Bench: From Screen Recordings to Faithful and Verifiable Computer-Use Benchmarks | Yash Maheshwari, Kaustubh D. Dhole, Suhana Bedi et al. | [Abstract](https://arxiv.org/abs/2611.39246v1) / [PDF](https://arxiv.org/pdf/2611.39246v1) |
| [`2611.35783v2`](https://arxiv.org/abs/2611.35783v2) | 2026-11-26 | WeaveMX: Zero-Code Orchestration of Structured Multi-Agent Systems for Asset Generation | Martin Lukasiewycz | [Abstract](https://arxiv.org/abs/2611.35783v2) / [PDF](https://arxiv.org/pdf/2611.35783v2) |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | 2026-11-25 | Capturing Design Intent Before The Code | Jens Krijgsman, Gideon Maillette de Buy Wenniger, Clara Maathuis | [Abstract](https://arxiv.org/abs/2611.35056v1) / [PDF](https://arxiv.org/pdf/2611.35056v1) |
| [`2611.29942v1`](https://arxiv.org/abs/2611.29942v1) | 2026-11-23 | LLM-Assisted Software Migration: from Module-Level Transformation to Repository-Level Integration | Yanan Zhang, Shengqi Liu, Tao Zhang et al. | [Abstract](https://arxiv.org/abs/2611.29942v1) / [PDF](https://arxiv.org/pdf/2611.29942v1) |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | 2026-11-14 | When the Mythical Man-Month Meets Agentic Web Systems: Structured Coordination for Scalable Development | Zhiyao Wu, Zi Liang, Haibo Hu | [Abstract](https://arxiv.org/abs/2611.19140v1) / [PDF](https://arxiv.org/pdf/2611.19140v1) |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | 2026-11-09 | WorkflowArena: Benchmarking Executable Workflow Orchestration in LLM-Based Multi-Agent Systems | Zheng Jiang, Fang Niu, Bo Peng et al. | [Abstract](https://arxiv.org/abs/2611.12856v1) / [PDF](https://arxiv.org/pdf/2611.12856v1) |

## Short Notes

* **[`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) (Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm):** Large language models (LLMs) and tool-using agents are changing software development from human-directed code production toward delegated, multi-step engineering execution.
* **[`2612.03700v1`](https://arxiv.org/abs/2612.03700v1) (Secure-Miner: Improving Secure Code Generation for LLMs by Mining Secure Coding Practices):** Most existing research on secure code generation for Large Language Models (LLMs) heavily relies on disclosed vulnerability reports or synthetic datasets for.
* **[`2611.39246v1`](https://arxiv.org/abs/2611.39246v1) (Screen2Bench: From Screen Recordings to Faithful and Verifiable Computer-Use Benchmarks):** Evaluating computer-use agents in realistic environments is challenging, particularly in healthcare, where access to proprietary applications is often restricted.
* **[`2611.35783v2`](https://arxiv.org/abs/2611.35783v2) (WeaveMX: Zero-Code Orchestration of Structured Multi-Agent Systems for Asset Generation):** Single-prompt Large Language Model (LLM) inference works well for self-contained queries, but generating complex, multi-part digital assets requires coordinated multi-agent systems (MAS).
* **[`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) (Capturing Design Intent Before The Code):** Generative AI is transforming software development, but its impact on early stage engineering practices remains limited.
* **[`2611.29942v1`](https://arxiv.org/abs/2611.29942v1) (LLM-Assisted Software Migration: from Module-Level Transformation to Repository-Level Integration):** Software migration adapts an existing implementation to a new language, version, API, framework, or platform while preserving its behavior.
* **[`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) (When the Mythical Man-Month Meets Agentic Web Systems: Structured Coordination for Scalable Development):** As agentic systems are increasingly deployed to support complex Web tasks, multi-agent architectures offer greater parallelism, specialization, and task coverage.
* **[`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) (WorkflowArena: Benchmarking Executable Workflow Orchestration in LLM-Based Multi-Agent Systems):** Large language model agents are increasingly deployed as multi-agent systems rather than as a standalone model operating within a single context.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
