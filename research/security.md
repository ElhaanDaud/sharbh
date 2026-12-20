# Agent Security, Sandboxing, and Prompt Injection

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Verified Literature Brief
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Sharbh Components:** `srx-sandbox, AgentPolicyGate, TrustRank`
* **Source:** arXiv API via `literature-search-arxiv` skill (2026-12-19)
* **License Note:** Check each paper license on its arXiv page before reuse.

## Summary

Security papers show role confusion, cross-session stored prompt injection, and string-based authority failures across tool-using agents.

Sharbh enforces OS sandboxes, Z3-checked `Cedar` policies, single-hop `AgentPolicyGate`, and `TrustRank × ActionRisk` memory non-amplification.

## Verified arXiv Papers

| arXiv ID | Published | Title | Authors | Links |
| :--- | :--- | :--- | :--- | :--- |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | 2026-09-08 | Authority Is Not a String: A Capability-Scoped Harness for Prompt-Injection-Resistant Coding Agents | Dimitrios Stamatios Bouras, Yihan Dai, Sergey Mechtaev | [Abstract](https://arxiv.org/abs/2609.08371v1) / [PDF](https://arxiv.org/pdf/2609.08371v1) |
| [`2603.12277v6`](https://arxiv.org/abs/2603.12277v6) | 2026-02-22 | Prompt Injection as Role Confusion | Charles Ye, Jasmine Cui, Dylan Hadfield-Menell | [Abstract](https://arxiv.org/abs/2603.12277v6) / [PDF](https://arxiv.org/pdf/2603.12277v6) |
| [`2509.25448v3`](https://arxiv.org/abs/2509.25448v3) | 2025-09-29 | Fingerprinting LLMs via Prompt Injection | Yuepeng Hu, Zhengyuan Jiang, Mengyuan Li et al. | [Abstract](https://arxiv.org/abs/2509.25448v3) / [PDF](https://arxiv.org/pdf/2509.25448v3) |
| [`2510.12252v2`](https://arxiv.org/abs/2510.12252v2) | 2025-10-14 | PromptLocate: Localizing Prompt Injection Attacks | Yuqi Jia, Yupei Liu, Zedian Shao et al. | [Abstract](https://arxiv.org/abs/2510.12252v2) / [PDF](https://arxiv.org/pdf/2510.12252v2) |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | 2023-06-08 | Prompt Injection attack against LLM-integrated Applications | Yi Liu, Gelei Deng, Yuekang Li et al. | [Abstract](https://arxiv.org/abs/2306.05499v3) / [PDF](https://arxiv.org/pdf/2306.05499v3) |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | 2026-06-03 | What If Prompt Injection Never Left? Rethinking Agent Security through Cross-Session Stored Prompt Injection | Yuanbo Xie, Wenlei Zhu, Tianyun Liu et al. | [Abstract](https://arxiv.org/abs/2606.04425v2) / [PDF](https://arxiv.org/pdf/2606.04425v2) |
| [`2507.13169v1`](https://arxiv.org/abs/2507.13169v1) | 2025-07-17 | Prompt Injection 2.0: Hybrid AI Threats | Jeremy McHugh, Kristina Šekrst, Jon Cefalu | [Abstract](https://arxiv.org/abs/2507.13169v1) / [PDF](https://arxiv.org/pdf/2507.13169v1) |
| [`2510.19207v2`](https://arxiv.org/abs/2510.19207v2) | 2025-10-22 | Defending Against Prompt Injection with DataFilter | Yizhu Wang, Sizhe Chen, Raghad Alkhudair et al. | [Abstract](https://arxiv.org/abs/2510.19207v2) / [PDF](https://arxiv.org/pdf/2510.19207v2) |

## Short Notes

* **[`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) (Authority Is Not a String: A Capability-Scoped Harness for Prompt-Injection-Resistant Coding Agents):** Coding agents use system-level tools to read files, execute commands, and modify source code.
* **[`2603.12277v6`](https://arxiv.org/abs/2603.12277v6) (Prompt Injection as Role Confusion):** LLMs see the world as a single stream of text, partitioned into roles like <user> or <tool>.
* **[`2509.25448v3`](https://arxiv.org/abs/2509.25448v3) (Fingerprinting LLMs via Prompt Injection):** Large language models (LLMs) are often modified after release through post-processing such as post-training or quantization, which makes it challenging to determine.
* **[`2510.12252v2`](https://arxiv.org/abs/2510.12252v2) (PromptLocate: Localizing Prompt Injection Attacks):** Prompt injection attacks deceive a large language model into completing an attacker-specified task instead of its intended task by contaminating its input.
* **[`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) (Prompt Injection attack against LLM-integrated Applications):** Large Language Models (LLMs), renowned for their superior proficiency in language comprehension and generation, stimulate a vibrant ecosystem of applications around them.
* **[`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) (What If Prompt Injection Never Left? Rethinking Agent Security through Cross-Session Stored Prompt Injection):** Modern agentic systems fundamentally reshape the security boundary of LLMs by introducing persistent system state including memories, filesystems, tools, and other long-lived.
* **[`2507.13169v1`](https://arxiv.org/abs/2507.13169v1) (Prompt Injection 2.0: Hybrid AI Threats):** Prompt injection attacks, where malicious input is designed to manipulate AI systems into ignoring their original instructions and following unauthorized commands instead.
* **[`2510.19207v2`](https://arxiv.org/abs/2510.19207v2) (Defending Against Prompt Injection with DataFilter):** When large language model (LLM) agents are increasingly deployed to automate tasks and interact with untrusted external data, prompt injection emerges as.

## References

* [Research Index](./README.md)
* [BibTeX Bibliography](./references.bib)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
