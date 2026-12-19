# Sharbh arXiv Research Index

This directory stores curated arXiv literature metadata, BibTeX entries, and topic briefs for Sharbh. It uses ASD-STE100 Issue 9 prose.

> [!IMPORTANT]
> These records come from the `literature-search-arxiv` skill. Review the arXiv API Terms of Use at https://info.arxiv.org/help/api/index.html. Check each paper license on arXiv before reuse or redistribution. Sharbh commits no third-party PDF files.

## Topic-to-Component Map

```mermaid
flowchart LR
    T1["01 Coding Agents and ADEs"]
    T2["02 Multi-Agent Orchestration"]
    T3["03 Agent Security and CaMeL"]
    T4["04 Formal Verification and Rust"]
    T5["05 Memory and Code Indexing"]
    T6["06 Constrained Decoding"]
    T7["07 CRDTs and Local-First"]
    T8["08 Vulnerability and Fuzzing"]

    C1["ade-oracle and ADEMark"]
    C2["ade-kernel Task DAG and Refinery"]
    C3["ade-sandbox and Cedar Policy"]
    C4["ade-sf-worker, Z3, Verus, Lean 4"]
    C5["ade-index-worker and adebench"]
    C6["ade-llm-worker and llguidance"]
    C7["ade-collab-worker and iroh"]
    C8["ade-sf-worker Scanners and Fuzzing"]

    T1 --> C1
    T2 --> C2
    T3 --> C3
    T4 --> C4
    T5 --> C5
    T6 --> C6
    T7 --> C7
    T8 --> C8
```

## Topic Briefs and Data Files

| File | Topic | Sharbh Components |
| :--- | :--- | :--- |
| [01-coding-agents-and-ades.md](./01-coding-agents-and-ades.md) | Coding Agents and ADE Benchmarks | `ade-agent-worker, ade-oracle, ADEMark` |
| [02-multi-agent-orchestration-and-review.md](./02-multi-agent-orchestration-and-review.md) | Multi-Agent Orchestration and Review | `ade-kernel, Refinery, EGM` |
| [03-agent-security-sandboxing-and-prompt-injection.md](./03-agent-security-sandboxing-and-prompt-injection.md) | Agent Security, Sandboxing, and Prompt Injection | `ade-sandbox, AgentPolicyGate, TrustRank` |
| [04-formal-verification-rust-and-proof-assistants.md](./04-formal-verification-rust-and-proof-assistants.md) | Formal Verification, Rust, and Proof Assistants | `ade-sf-worker, Z3, Verus, Lean 4` |
| [05-agent-memory-and-code-indexing.md](./05-agent-memory-and-code-indexing.md) | Agent Memory and Code Indexing | `ade-index-worker, ade-kernel.db, adebench` |
| [06-constrained-decoding-and-local-llm-distillation.md](./06-constrained-decoding-and-local-llm-distillation.md) | Constrained Decoding and Local LLM Distillation | `ade-llm-worker, llguidance` |
| [07-crdts-and-local-first-collaboration.md](./07-crdts-and-local-first-collaboration.md) | CRDTs and Local-First Collaboration | `ade-collab-worker, iroh, DeltaDB` |
| [08-vulnerability-discovery-and-fuzzing.md](./08-vulnerability-discovery-and-fuzzing.md) | Vulnerability Discovery and Fuzzing | `ade-sf-worker, VVAH, Strix, cargo-fuzz` |
| [papers.json](./papers.json) | Deduplicated verified JSON records (63 papers) | Machine-readable index |
| [references.bib](./references.bib) | Valid BibTeX bibliography (63 entries) | Citation export |

## Master Paper List (63 Verified Unique Papers)

| arXiv ID | Published | Category | Title | Abstract URL |
| :--- | :--- | :--- | :--- | :--- |
| [`2612.29125v1`](https://arxiv.org/abs/2612.29125v1) | 2026-12-17 | `cs.SE` | CuVerFlo: An Agentic Harness for Generating Formally Verified Rust CUDA Kernels | [Abstract](https://arxiv.org/abs/2612.29125v1) / [PDF](https://arxiv.org/pdf/2612.29125v1) |
| [`2612.28153v1`](https://arxiv.org/abs/2612.28153v1) | 2026-12-17 | `cs.CR` | LLM-Based Automated Penetration Testing | [Abstract](https://arxiv.org/abs/2612.28153v1) / [PDF](https://arxiv.org/pdf/2612.28153v1) |
| [`2612.27877v1`](https://arxiv.org/abs/2612.27877v1) | 2026-12-17 | `cs.CR` | CyberTempt: Measuring Whether Agents Exploit Software Vulnerabilities as Shortcuts on Benign Operational Tasks | [Abstract](https://arxiv.org/abs/2612.27877v1) / [PDF](https://arxiv.org/pdf/2612.27877v1) |
| [`2612.27096v1`](https://arxiv.org/abs/2612.27096v1) | 2026-12-16 | `cs.AI` | CyberMaze: Automatically Crafting Multi-Host CTF Scenarios for AI Agents | [Abstract](https://arxiv.org/abs/2612.27096v1) / [PDF](https://arxiv.org/pdf/2612.27096v1) |
| [`2612.26821v1`](https://arxiv.org/abs/2612.26821v1) | 2026-12-16 | `cs.AR` | Triptych: Benchmarking LLM Agents on RTL Bugs with Linked Root Causes, Assertions, and Stimuli | [Abstract](https://arxiv.org/abs/2612.26821v1) / [PDF](https://arxiv.org/pdf/2612.26821v1) |
| [`2612.26703v1`](https://arxiv.org/abs/2612.26703v1) | 2026-12-16 | `cs.CR` | Building Better WebAssembly Decompilers with Large Language Models | [Abstract](https://arxiv.org/abs/2612.26703v1) / [PDF](https://arxiv.org/pdf/2612.26703v1) |
| [`2612.26660v1`](https://arxiv.org/abs/2612.26660v1) | 2026-12-16 | `cs.CR` | AgentTrickster: Adaptive Issue Generation for Vulnerability Induction Through Coding Agents | [Abstract](https://arxiv.org/abs/2612.26660v1) / [PDF](https://arxiv.org/pdf/2612.26660v1) |
| [`2612.26154v1`](https://arxiv.org/abs/2612.26154v1) | 2026-12-16 | `cs.CR` | SoK: A Claim-Level Evidence Map of LLM-Assisted Vulnerability Discovery and Its Transfer Limits | [Abstract](https://arxiv.org/abs/2612.26154v1) / [PDF](https://arxiv.org/pdf/2612.26154v1) |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | 2026-12-16 | `cs.SE` | Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm | [Abstract](https://arxiv.org/abs/2612.25996v1) / [PDF](https://arxiv.org/pdf/2612.25996v1) |
| [`2612.25038v1`](https://arxiv.org/abs/2612.25038v1) | 2026-12-15 | `cs.CR` | Multi-Agent Zero Trust Framework for Cyber Attacks Detection and Mitigation | [Abstract](https://arxiv.org/abs/2612.25038v1) / [PDF](https://arxiv.org/pdf/2612.25038v1) |
| [`2612.24445v2`](https://arxiv.org/abs/2612.24445v2) | 2026-12-15 | `cs.CR` | Akvan: An AI Worm with no Off Switch - and No Clear Way to Find One | [Abstract](https://arxiv.org/abs/2612.24445v2) / [PDF](https://arxiv.org/pdf/2612.24445v2) |
| [`2612.24169v1`](https://arxiv.org/abs/2612.24169v1) | 2026-12-15 | `cs.PL` | PL-Bench: Can LLM Agents Construct Mechanized Proofs of Type System Metatheory? | [Abstract](https://arxiv.org/abs/2612.24169v1) / [PDF](https://arxiv.org/pdf/2612.24169v1) |
| [`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) | 2026-12-14 | `cs.AI` | From Retrieval to Prompt Construction: Diagnosing Information Loss in Single-Pass Bug Fixing | [Abstract](https://arxiv.org/abs/2612.21797v1) / [PDF](https://arxiv.org/pdf/2612.21797v1) |
| [`2612.21492v1`](https://arxiv.org/abs/2612.21492v1) | 2026-12-14 | `cs.AI` | Uproot: Black-Box Discovery of Re-Derivation Routes for Fact Forgetting in LLM Agent Memory | [Abstract](https://arxiv.org/abs/2612.21492v1) / [PDF](https://arxiv.org/pdf/2612.21492v1) |
| [`2612.18321v1`](https://arxiv.org/abs/2612.18321v1) | 2026-12-11 | `cs.AI` | How Humans Could Tame AI Agents: Contract-Based, Ontology-Grounded and Verifiable Governance of LLM Agents | [Abstract](https://arxiv.org/abs/2612.18321v1) / [PDF](https://arxiv.org/pdf/2612.18321v1) |
| [`2612.18102v1`](https://arxiv.org/abs/2612.18102v1) | 2026-12-11 | `cs.CR` | CyberPlayground: A Controllable Benchmark for Repository-Level Agentic Vulnerability Discovery | [Abstract](https://arxiv.org/abs/2612.18102v1) / [PDF](https://arxiv.org/pdf/2612.18102v1) |
| [`2612.11982v1`](https://arxiv.org/abs/2612.11982v1) | 2026-12-07 | `cs.CL` | FlashMEM: Bridging Agent Memory and Efficient LLM Inference | [Abstract](https://arxiv.org/abs/2612.11982v1) / [PDF](https://arxiv.org/pdf/2612.11982v1) |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | 2026-12-03 | `cs.SE` | Who Checks the Model Checkers: Hardened Testing of TLA+ Tools | [Abstract](https://arxiv.org/abs/2612.06013v1) / [PDF](https://arxiv.org/pdf/2612.06013v1) |
| [`2612.05645v1`](https://arxiv.org/abs/2612.05645v1) | 2026-12-03 | `cs.CL` | E2Mem: Learning to Evolve Agentic Memory Efficiently via Reasoning within Semantic Boundaries | [Abstract](https://arxiv.org/abs/2612.05645v1) / [PDF](https://arxiv.org/pdf/2612.05645v1) |
| [`2612.05192v1`](https://arxiv.org/abs/2612.05192v1) | 2026-12-03 | `cs.SE` | Test-Centric Code Generation: Enhancing Test Diversity, Reliability, and Utilization | [Abstract](https://arxiv.org/abs/2612.05192v1) / [PDF](https://arxiv.org/pdf/2612.05192v1) |
| [`2612.03700v1`](https://arxiv.org/abs/2612.03700v1) | 2026-12-02 | `cs.CR` | Secure-Miner: Improving Secure Code Generation for LLMs by Mining Secure Coding Practices | [Abstract](https://arxiv.org/abs/2612.03700v1) / [PDF](https://arxiv.org/pdf/2612.03700v1) |
| [`2611.39246v1`](https://arxiv.org/abs/2611.39246v1) | 2026-11-29 | `cs.MA` | Screen2Bench: From Screen Recordings to Faithful and Verifiable Computer-Use Benchmarks | [Abstract](https://arxiv.org/abs/2611.39246v1) / [PDF](https://arxiv.org/pdf/2611.39246v1) |
| [`2611.36857v3`](https://arxiv.org/abs/2611.36857v3) | 2026-11-27 | `cs.AR` | QiMeng-TheoremV: Agentic Theorem Proving with Speculated IRs for Large-Scale RTL Formal Verification | [Abstract](https://arxiv.org/abs/2611.36857v3) / [PDF](https://arxiv.org/pdf/2611.36857v3) |
| [`2611.35783v2`](https://arxiv.org/abs/2611.35783v2) | 2026-11-26 | `cs.AI` | WeaveMX: Zero-Code Orchestration of Structured Multi-Agent Systems for Asset Generation | [Abstract](https://arxiv.org/abs/2611.35783v2) / [PDF](https://arxiv.org/pdf/2611.35783v2) |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | 2026-11-25 | `cs.SE` | Capturing Design Intent Before The Code | [Abstract](https://arxiv.org/abs/2611.35056v1) / [PDF](https://arxiv.org/pdf/2611.35056v1) |
| [`2611.29942v1`](https://arxiv.org/abs/2611.29942v1) | 2026-11-23 | `cs.SE` | LLM-Assisted Software Migration: from Module-Level Transformation to Repository-Level Integration | [Abstract](https://arxiv.org/abs/2611.29942v1) / [PDF](https://arxiv.org/pdf/2611.29942v1) |
| [`2611.26221v1`](https://arxiv.org/abs/2611.26221v1) | 2026-11-19 | `cs.PL` | Sightline: Calibrated Data-Flow Summaries for LLM-Integrated Applications | [Abstract](https://arxiv.org/abs/2611.26221v1) / [PDF](https://arxiv.org/pdf/2611.26221v1) |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | 2026-11-14 | `cs.SE` | When the Mythical Man-Month Meets Agentic Web Systems: Structured Coordination for Scalable Development | [Abstract](https://arxiv.org/abs/2611.19140v1) / [PDF](https://arxiv.org/pdf/2611.19140v1) |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | 2026-11-09 | `cs.CL` | WorkflowArena: Benchmarking Executable Workflow Orchestration in LLM-Based Multi-Agent Systems | [Abstract](https://arxiv.org/abs/2611.12856v1) / [PDF](https://arxiv.org/pdf/2611.12856v1) |
| [`2610.41536v3`](https://arxiv.org/abs/2610.41536v3) | 2026-10-30 | `cs.LO` | DAPS: Dependency-Aware Premise Selection for LLM Theorem Proving | [Abstract](https://arxiv.org/abs/2610.41536v3) / [PDF](https://arxiv.org/pdf/2610.41536v3) |
| [`2610.29755v1`](https://arxiv.org/abs/2610.29755v1) | 2026-10-21 | `cs.SE` | VeruSteer: Learning What to Repair Next in Verus | [Abstract](https://arxiv.org/abs/2610.29755v1) / [PDF](https://arxiv.org/pdf/2610.29755v1) |
| [`2612.25200v1`](https://arxiv.org/abs/2612.25200v1) | 2026-10-14 | `cs.DB` | Text Editing with Character IDs: Collaboration Made Simple | [Abstract](https://arxiv.org/abs/2612.25200v1) / [PDF](https://arxiv.org/pdf/2612.25200v1) |
| [`2609.39869v1`](https://arxiv.org/abs/2609.39869v1) | 2026-09-30 | `cs.AI` | GrammarRL: Effective Grammar-Constrained Decoding via Reinforcement Learning | [Abstract](https://arxiv.org/abs/2609.39869v1) / [PDF](https://arxiv.org/pdf/2609.39869v1) |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | 2026-09-08 | `cs.SE` | Authority Is Not a String: A Capability-Scoped Harness for Prompt-Injection-Resistant Coding Agents | [Abstract](https://arxiv.org/abs/2609.08371v1) / [PDF](https://arxiv.org/pdf/2609.08371v1) |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | 2026-09-08 | `cs.AI` | SWE-Bench Pro Verified: A Reliable Benchmark for Software Engineering Agents | [Abstract](https://arxiv.org/abs/2609.08149v3) / [PDF](https://arxiv.org/pdf/2609.08149v3) |
| [`2608.19799v2`](https://arxiv.org/abs/2608.19799v2) | 2026-08-20 | `cs.CL` | SWE-bench Science: Can Coding Agents Resolve Engineering Tasks in Science? | [Abstract](https://arxiv.org/abs/2608.19799v2) / [PDF](https://arxiv.org/pdf/2608.19799v2) |
| [`2608.10137v2`](https://arxiv.org/abs/2608.10137v2) | 2026-08-10 | `cs.CL` | The Parser Already Knows: Lightweight Bias Correction in Constrained Decoding | [Abstract](https://arxiv.org/abs/2608.10137v2) / [PDF](https://arxiv.org/pdf/2608.10137v2) |
| [`2608.05493v1`](https://arxiv.org/abs/2608.05493v1) | 2026-08-06 | `cs.PL` | Learning Context-Free Grammars for Grammar-Constrained Decoding via Declarative Agentic Programming with Guarantees | [Abstract](https://arxiv.org/abs/2608.05493v1) / [PDF](https://arxiv.org/pdf/2608.05493v1) |
| [`2607.28101v1`](https://arxiv.org/abs/2607.28101v1) | 2026-07-30 | `cs.DC` | ESBT: A Scalable and Deterministic Sequence CRDT for Distributed Collaborative Editing | [Abstract](https://arxiv.org/abs/2607.28101v1) / [PDF](https://arxiv.org/pdf/2607.28101v1) |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | 2026-06-10 | `cs.CR` | Grammar-Constrained Decoding Can Jailbreak LLMs into Generating Malicious Code | [Abstract](https://arxiv.org/abs/2606.11817v3) / [PDF](https://arxiv.org/pdf/2606.11817v3) |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | 2026-06-03 | `cs.CR` | What If Prompt Injection Never Left? Rethinking Agent Security through Cross-Session Stored Prompt Injection | [Abstract](https://arxiv.org/abs/2606.04425v2) / [PDF](https://arxiv.org/pdf/2606.04425v2) |
| [`2604.28028v1`](https://arxiv.org/abs/2604.28028v1) | 2026-04-30 | `cs.CL` | Reliable Answers for Recurring Questions: Boosting Text-to-SQL Accuracy with Template Constrained Decoding | [Abstract](https://arxiv.org/abs/2604.28028v1) / [PDF](https://arxiv.org/pdf/2604.28028v1) |
| [`2603.12277v6`](https://arxiv.org/abs/2603.12277v6) | 2026-02-22 | `cs.CL` | Prompt Injection as Role Confusion | [Abstract](https://arxiv.org/abs/2603.12277v6) / [PDF](https://arxiv.org/pdf/2603.12277v6) |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | 2026-02-08 | `cs.CL` | The Hidden Cost of Structured Generation in LLMs: Draft-Conditioned Constrained Decoding | [Abstract](https://arxiv.org/abs/2603.03305v2) / [PDF](https://arxiv.org/pdf/2603.03305v2) |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | 2025-11-20 | `cs.SE` | Investigating Test Overfitting on SWE-bench | [Abstract](https://arxiv.org/abs/2511.16858v3) / [PDF](https://arxiv.org/pdf/2511.16858v3) |
| [`2510.19207v2`](https://arxiv.org/abs/2510.19207v2) | 2025-10-22 | `cs.CR` | Defending Against Prompt Injection with DataFilter | [Abstract](https://arxiv.org/abs/2510.19207v2) / [PDF](https://arxiv.org/pdf/2510.19207v2) |
| [`2510.12252v2`](https://arxiv.org/abs/2510.12252v2) | 2025-10-14 | `cs.CR` | PromptLocate: Localizing Prompt Injection Attacks | [Abstract](https://arxiv.org/abs/2510.12252v2) / [PDF](https://arxiv.org/pdf/2510.12252v2) |
| [`2509.25448v3`](https://arxiv.org/abs/2509.25448v3) | 2025-09-29 | `cs.CR` | Fingerprinting LLMs via Prompt Injection | [Abstract](https://arxiv.org/abs/2509.25448v3) / [PDF](https://arxiv.org/pdf/2509.25448v3) |
| [`2507.13169v1`](https://arxiv.org/abs/2507.13169v1) | 2025-07-17 | `cs.CR` | Prompt Injection 2.0: Hybrid AI Threats | [Abstract](https://arxiv.org/abs/2507.13169v1) / [PDF](https://arxiv.org/pdf/2507.13169v1) |
| [`2507.00014v1`](https://arxiv.org/abs/2507.00014v1) | 2025-06-13 | `cs.LG` | SWE-Bench-CL: Continual Learning for Coding Agents | [Abstract](https://arxiv.org/abs/2507.00014v1) / [PDF](https://arxiv.org/pdf/2507.00014v1) |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | 2025-06-10 | `cs.SE` | UTBoost: Rigorous Evaluation of Coding Agents on SWE-Bench | [Abstract](https://arxiv.org/abs/2506.09289v1) / [PDF](https://arxiv.org/pdf/2506.09289v1) |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | 2025-05-29 | `cs.SE` | SWE-bench Goes Live! | [Abstract](https://arxiv.org/abs/2505.23419v2) / [PDF](https://arxiv.org/pdf/2505.23419v2) |
| [`2503.18455v1`](https://arxiv.org/abs/2503.18455v1) | 2025-03-24 | `cs.SE` | SEAlign: Alignment Training for Software Engineering Agent | [Abstract](https://arxiv.org/abs/2503.18455v1) / [PDF](https://arxiv.org/pdf/2503.18455v1) |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | 2025-02-07 | `cs.CL` | Flexible and Efficient Grammar-Constrained Decoding | [Abstract](https://arxiv.org/abs/2502.05111v2) / [PDF](https://arxiv.org/pdf/2502.05111v2) |
| [`2410.06992v2`](https://arxiv.org/abs/2410.06992v2) | 2024-10-09 | `cs.SE` | SWE-Bench+: Enhanced Coding Benchmark for LLMs | [Abstract](https://arxiv.org/abs/2410.06992v2) / [PDF](https://arxiv.org/pdf/2410.06992v2) |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | 2024-09-21 | `cs.DC` | Collaborative Text Editing with Eg-walker: Better, Faster, Smaller | [Abstract](https://arxiv.org/abs/2409.14252v1) / [PDF](https://arxiv.org/pdf/2409.14252v1) |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | 2023-06-08 | `cs.CR` | Prompt Injection attack against LLM-integrated Applications | [Abstract](https://arxiv.org/abs/2306.05499v3) / [PDF](https://arxiv.org/pdf/2306.05499v3) |
| [`2305.13971v6`](https://arxiv.org/abs/2305.13971v6) | 2023-05-23 | `cs.CL` | Grammar-Constrained Decoding for Structured NLP Tasks without Finetuning | [Abstract](https://arxiv.org/abs/2305.13971v6) / [PDF](https://arxiv.org/pdf/2305.13971v6) |
| [`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) | 2020-06-18 | `cs.DC` | The Only Undoable CRDTs are Counters | [Abstract](https://arxiv.org/abs/2006.10494v1) / [PDF](https://arxiv.org/pdf/2006.10494v1) |
| [`1810.02137v1`](https://arxiv.org/abs/1810.02137v1) | 2018-10-04 | `cs.DC` | Real Differences between OT and CRDT for Co-Editors | [Abstract](https://arxiv.org/abs/1810.02137v1) / [PDF](https://arxiv.org/pdf/1810.02137v1) |
| [`1708.04754v4`](https://arxiv.org/abs/1708.04754v4) | 2017-08-16 | `cs.DC` | Specification and Implementation of Replicated List: The Jupiter Protocol Revisited | [Abstract](https://arxiv.org/abs/1708.04754v4) / [PDF](https://arxiv.org/pdf/1708.04754v4) |
| [`1207.5990v1`](https://arxiv.org/abs/1207.5990v1) | 2012-07-25 | `cs.DC` | File system on CRDT | [Abstract](https://arxiv.org/abs/1207.5990v1) / [PDF](https://arxiv.org/pdf/1207.5990v1) |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | 2009-07-06 | `cs.DC` | CRDTs: Consistency without concurrency control | [Abstract](https://arxiv.org/abs/0907.0929v1) / [PDF](https://arxiv.org/pdf/0907.0929v1) |

## Cross-References

* [Root README](../README.md)
* [Sharbh Concept Brief](../design/sharbh_modular_rust_ade.md)
* [ADE Landscape Matrix](../design/ade_landscape_matrix.md)
* [Design Directory Index](../design/INDEX.md)
