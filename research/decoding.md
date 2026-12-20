# Constrained Decoding and Local LLM Distillation

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-llm, llguidance`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Papers analyze grammar-constrained decoding speed, parser bias correction, draft-conditioned cost, and grammar-driven jailbreak risks.

Sharbh uses pure-Rust `llguidance` inside `srx-llm` and keeps `Cedar` policy plus sandbox gates outside token decoding.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2305.13971v6`](https://arxiv.org/abs/2305.13971v6) | 2023-05-23 | Grammar-Constrained Decoding for Structured NLP Tasks without Finetuning | Saibo Geng, Martin Josifoski, Maxime Peyrard et al. | [Abstract](https://arxiv.org/abs/2305.13971v6) / [PDF](https://arxiv.org/pdf/2305.13971v6) |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | 2025-02-07 | Flexible and Efficient Grammar-Constrained Decoding | Kanghee Park, Timothy Zhou, Loris D'Antoni | [Abstract](https://arxiv.org/abs/2502.05111v2) / [PDF](https://arxiv.org/pdf/2502.05111v2) |
| [`2609.39869v1`](https://arxiv.org/abs/2609.39869v1) | 2026-09-30 | GrammarRL: Effective Grammar-Constrained Decoding via Reinforcement Learning | Gabriele Tuccio, Antonino Furnari, Aldo Gangemi et al. | [Abstract](https://arxiv.org/abs/2609.39869v1) / [PDF](https://arxiv.org/pdf/2609.39869v1) |
| [`2608.05493v1`](https://arxiv.org/abs/2608.05493v1) | 2026-08-06 | Learning Context-Free Grammars for Grammar-Constrained Decoding via Declarative Agentic Programming with Guarantees | Kevin Cheang, Geoff Hulette, Rahul Kumar et al. | [Abstract](https://arxiv.org/abs/2608.05493v1) / [PDF](https://arxiv.org/pdf/2608.05493v1) |
| [`2608.10137v2`](https://arxiv.org/abs/2608.10137v2) | 2026-08-10 | The Parser Already Knows: Lightweight Bias Correction in Constrained Decoding | Işıl Özgü, Yaoxuan Wu, Guy Van den Broeck et al. | [Abstract](https://arxiv.org/abs/2608.10137v2) / [PDF](https://arxiv.org/pdf/2608.10137v2) |
| [`2604.28028v1`](https://arxiv.org/abs/2604.28028v1) | 2026-04-30 | Reliable Answers for Recurring Questions: Boosting Text-to-SQL Accuracy with Template Constrained Decoding | Smit Jivani, Sarvam Maheshwari, Sunita Sarawagi | [Abstract](https://arxiv.org/abs/2604.28028v1) / [PDF](https://arxiv.org/pdf/2604.28028v1) |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | 2026-06-10 | Grammar-Constrained Decoding Can Jailbreak LLMs into Generating Malicious Code | Yitong Zhang, Shiteng Lu, Jia Li | [Abstract](https://arxiv.org/abs/2606.11817v3) / [PDF](https://arxiv.org/pdf/2606.11817v3) |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | 2026-02-08 | The Hidden Cost of Structured Generation in LLMs: Draft-Conditioned Constrained Decoding | Avinash Reddy, Thayne T. Walker, James S. Ide et al. | [Abstract](https://arxiv.org/abs/2603.03305v2) / [PDF](https://arxiv.org/pdf/2603.03305v2) |

## Short Notes

* **[`2305.13971v6`](https://arxiv.org/abs/2305.13971v6) (Grammar-Constrained Decoding for Structured NLP Tasks without Finetuning):** Despite their impressive performance, large language models (LMs) still struggle with reliably generating complex output structures when not finetuned to follow the.
* **[`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) (Flexible and Efficient Grammar-Constrained Decoding):** Large Language Models (LLMs) are often asked to generate structured outputs that obey precise syntactic rules, such as code snippets or formatted.
* **[`2609.39869v1`](https://arxiv.org/abs/2609.39869v1) (GrammarRL: Effective Grammar-Constrained Decoding via Reinforcement Learning):** Grammar-constrained generation guarantees syntactic validity, but can use degrade semantic quality when the model's preferred outputs are poorly aligned with the imposed.
* **[`2608.05493v1`](https://arxiv.org/abs/2608.05493v1) (Learning Context-Free Grammars for Grammar-Constrained Decoding via Declarative Agentic Programming with Guarantees):** Language models (LMs) are increasingly used to interact with external services via programs written in domain-specific languages (DSLs).
* **[`2608.10137v2`](https://arxiv.org/abs/2608.10137v2) (The Parser Already Knows: Lightweight Bias Correction in Constrained Decoding):** Grammar Constrained Decoding (GCD) forces Language Models (LMs) to produce syntactically valid outputs by masking out non-conforming tokens at each step.
* **[`2604.28028v1`](https://arxiv.org/abs/2604.28028v1) (Reliable Answers for Recurring Questions: Boosting Text-to-SQL Accuracy with Template Constrained Decoding):** Large language models (LLMs) have revolutionized Text-to-SQL generation, allowing users to query structured data using natural language with growing ease.
* **[`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) (Grammar-Constrained Decoding Can Jailbreak LLMs into Generating Malicious Code):** Large Language Models (LLMs) are increasingly used for code generation, raising concerns that they may be misused to produce malicious code.
* **[`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) (The Hidden Cost of Structured Generation in LLMs: Draft-Conditioned Constrained Decoding):** Large language models (LLMs) are increasingly used to generate executable outputs, JSON objects, and API calls, where a single syntax error can.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
