# Sharbh Research Index

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.1.0-alpha.1`
* **Status:** Verified Literature Catalog
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

<!-- srx:sync:start:research_index_summary -->
* **Version:** `0.1.0-alpha.1` | **Verified Papers:** 103 | **Domain Briefs:** 12
<!-- srx:sync:end:research_index_summary -->

This directory holds Sharbh's verified academic literature catalog, claim-to-architecture briefs, PRISMA-S discovery receipts, and BibTeX bibliography. `srx-research` generates this index and all domain briefs from [catalog.json](./catalog.json).

> [!IMPORTANT]
> Follow [protocol.md](./protocol.md) for all admissions. Check each paper license before reuse or redistribution. Sharbh commits zero third-party PDF files; local full-text cache files stay under gitignored `.srx/research-cache/`.

## Domain-to-Component Map

```mermaid
flowchart LR
    D1["Coding Agents and ADE Benchmarks"] --> C1["srx-agent, srx-oracle, ADEMark"]
    D2["Multi-Agent Orchestration and Review"] --> C2["srx-kernel, Refinery, EGM"]
    D3["Agent Security, Sandboxing, and Prompt Injection"] --> C3["srx-sandbox, srx-policy, AgentPolicyGate, TrustRank"]
    D4["Formal Verification, Rust, and Proof Assistants"] --> C4["srx-verify, cvc5, Verus, Miri"]
    D5["Agent Memory and Code Indexing"] --> C5["srx-index, srx-dream, adebench"]
    D6["Constrained Decoding and Local LLM Routing"] --> C6["srx-llm, llguidance"]
    D7["CRDTs and Local-First Collaboration"] --> C7["srx-collab, loro, DeltaDB"]
    D8["Vulnerability Discovery and Fuzzing"] --> C8["srx-verify, VVAH, cargo-fuzz, proptest"]
    D9["Text Buffers, Incremental Parsing, and Code Editing"] --> C9["srx-editor, ropey, tree-sitter"]
    D10["Terminal Emulation, Escape Security, and CLI Agents"] --> C10["srx-pty, srx-pty-sys, srx-oracle"]
    D11["QUIC, NAT Traversal, HTTP/3, and End-to-End Messaging"] --> C11["srx-collab, srx-relay, iroh"]
    D12["Streaming ASR, TTS, VAD, and Full-Duplex Voice Agents"] --> C12["srx-voice, srx-vad, srx-speech"]
```

## Domain Registry and Coverage

| Brief | Domain | Sharbh Specs and ADRs | Papers |
| :--- | :--- | :--- | ---: |
| [agents.md](./agents.md) | Coding Agents and ADE Benchmarks | [`specs/agent.md`](../specs/agent.md), [`specs/pty.md`](../specs/pty.md), [`adr/transport.md`](../adr/transport.md) | 13 |
| [orchestration.md](./orchestration.md) | Multi-Agent Orchestration and Review | [`specs/kernel.md`](../specs/kernel.md), [`adr/transport.md`](../adr/transport.md) | 7 |
| [security.md](./security.md) | Agent Security, Sandboxing, and Prompt Injection | [`specs/sandbox.md`](../specs/sandbox.md), [`adr/sandbox.md`](../adr/sandbox.md), [`adr/microvm.md`](../adr/microvm.md) | 17 |
| [verification.md](./verification.md) | Formal Verification, Rust, and Proof Assistants | [`specs/verify.md`](../specs/verify.md), [`adr/sandbox.md`](../adr/sandbox.md) | 9 |
| [memory.md](./memory.md) | Agent Memory and Code Indexing | [`specs/agent.md`](../specs/agent.md), [`specs/kernel.md`](../specs/kernel.md), [`adr/search.md`](../adr/search.md) | 8 |
| [decoding.md](./decoding.md) | Constrained Decoding and Local LLM Routing | [`specs/agent.md`](../specs/agent.md), [`adr/transport.md`](../adr/transport.md) | 10 |
| [crdt.md](./crdt.md) | CRDTs and Local-First Collaboration | [`specs/collab.md`](../specs/collab.md), [`adr/crdt.md`](../adr/crdt.md) | 10 |
| [fuzzing.md](./fuzzing.md) | Vulnerability Discovery and Fuzzing | [`specs/verify.md`](../specs/verify.md), [`adr/sandbox.md`](../adr/sandbox.md) | 7 |
| [editor.md](./editor.md) | Text Buffers, Incremental Parsing, and Code Editing | [`specs/surfaces.md`](../specs/surfaces.md), [`adr/buffer.md`](../adr/buffer.md), [`adr/ui.md`](../adr/ui.md) | 6 |
| [terminal.md](./terminal.md) | Terminal Emulation, Escape Security, and CLI Agents | [`specs/pty.md`](../specs/pty.md), [`adr/vt.md`](../adr/vt.md) | 5 |
| [transport.md](./transport.md) | QUIC, NAT Traversal, HTTP/3, and End-to-End Messaging | [`specs/collab.md`](../specs/collab.md), [`specs/proto.md`](../specs/proto.md), [`adr/transport.md`](../adr/transport.md) | 5 |
| [voice.md](./voice.md) | Streaming ASR, TTS, VAD, and Full-Duplex Voice Agents | [`specs/collab.md`](../specs/collab.md), [`adr/transport.md`](../adr/transport.md) | 6 |

## Mechanism and Data Files

| File | Purpose |
| :--- | :--- |
| [protocol.md](./protocol.md) | Research protocol, Trust Ladder, GRADE rubric, stopping rule, and query packs |
| [catalog.json](./catalog.json) | Single authoritative catalog (103 admitted, 103 claims, 0 cached PDFs, 11 rejected, 3 swept windows) |
| [receipts.jsonl](./receipts.jsonl) | Append-only PRISMA-S discovery receipt ledger |
| [papers.json](./papers.json) | Flat machine-readable paper export (103 entries) |
| [references.bib](./references.bib) | Deterministic BibTeX bibliography (103 entries) |

## Window Coverage Ledger

| Window | Run | Battery | Domains | Hits | Admitted | Rejected | Notes |
| :--- | :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| `2009-07-06..2026-12-17` | `2026-12-19` | `targeted` | agents, orchestration, security, verification, memory, decoding, crdt, fuzzing | 63 | 52 | 11 | Audited legacy arXiv sweep on 2026-12-20; retained 52 aligned papers, re-domained 8, rejected 11. |
| `1995-12-01..2026-12-20` | `2026-12-20` | `seed` | agents, orchestration, security, verification, memory, decoding, crdt, fuzzing, editor, terminal, transport, voice | 46 | 43 | 0 | Multi-channel seed sweep via arXiv, CrossRef, OpenAlex, and IETF RFC Editor; arXiv HTTP 429 logged and bridged via OpenAlex/CrossRef. |
| `1998-09-01..2026-12-20` | `2026-12-20` | `targeted` | agents, editor, terminal, voice | 8 | 8 | 0 | Pass 2 domain-deepening and citation-closure sweep via OpenAlex and CrossRef; closed the Freehand harness citation gap and brought all 12 domains to >=5 papers. |

## Master Paper Catalog (103 Verified Papers)

| ID | Published | Domain | Tier / GRADE | Relation | Venue | Title |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`2612.05192v1`](https://arxiv.org/abs/2612.05192v1) | 2026-12-03 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | Test-Centric Code Generation: Enhancing Test Diversity, Reliability, and Utilization |
| [`2612.02442`](https://arxiv.org/abs/2612.02442) | 2026-12-01 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | Freehand: The Bitter Lesson Comes to Agent Harnesses |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | 2026-09-08 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | SWE-Bench Pro Verified: A Reliable Benchmark for Software Engineering Agents |
| [`2609.01603v1`](https://arxiv.org/abs/2609.01603v1) | 2026-09-01 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | Efficient SWE Agent Benchmarking via Trajectory-Aware Evaluation |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | 2025-11-20 | [agents](./agents.md) | `T1` / `moderate` | `threat` | arXiv | Investigating Test Overfitting on SWE-bench |
| [`2412.21139`](https://arxiv.org/abs/2412.21139) | 2025-10-06 | [agents](./agents.md) | `T1` / `high` | `baseline` | ICML 2025 | Training Software Engineering Agents and Verifiers with SWE-Gym |
| [`2507.00014v1`](https://arxiv.org/abs/2507.00014v1) | 2025-06-13 | [agents](./agents.md) | `T1` / `moderate` | `baseline` | arXiv | SWE-Bench-CL: Continual Learning for Coding Agents |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | 2025-06-10 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | UTBoost: Rigorous Evaluation of Coding Agents on SWE-Bench |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | 2025-05-29 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | SWE-bench Goes Live! |
| [`2503.18455v1`](https://arxiv.org/abs/2503.18455v1) | 2025-03-24 | [agents](./agents.md) | `T1` / `moderate` | `baseline` | arXiv | SEAlign: Alignment Training for Software Engineering Agent |
| [`2410.06992v2`](https://arxiv.org/abs/2410.06992v2) | 2024-10-09 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | SWE-Bench+: Enhanced Coding Benchmark for LLMs |
| [`2407.01502v1`](https://arxiv.org/abs/2407.01502v1) | 2024-07-01 | [agents](./agents.md) | `T1` / `moderate` | `validate` | arXiv | AI Agents That Matter |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | 2024-05-31 | [agents](./agents.md) | `T1` / `high` | `baseline` | ICLR 2024 | SWE-bench: Can Language Models Resolve Real-World GitHub Issues? |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | 2026-12-16 | [orchestration](./orchestration.md) | `T1` / `moderate` | `adopt` | arXiv | Software Engineering 3.0: A Specification-Driven Agentic Engineering Paradigm |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | 2026-11-25 | [orchestration](./orchestration.md) | `T1` / `moderate` | `validate` | arXiv | Capturing Design Intent Before The Code |
| [`2611.29942v1`](https://arxiv.org/abs/2611.29942v1) | 2026-11-23 | [orchestration](./orchestration.md) | `T1` / `moderate` | `baseline` | arXiv | LLM-Assisted Software Migration: from Module-Level Transformation to Repository-Level Integration |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | 2026-11-14 | [orchestration](./orchestration.md) | `T1` / `moderate` | `validate` | arXiv | When the Mythical Man-Month Meets Agentic Web Systems: Structured Coordination for Scalable Development |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | 2026-11-09 | [orchestration](./orchestration.md) | `T1` / `moderate` | `validate` | arXiv | WorkflowArena: Benchmarking Executable Workflow Orchestration in LLM-Based Multi-Agent Systems |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | 2025-03-17 | [orchestration](./orchestration.md) | `T1` / `high` | `threat` | arXiv | Why Do Multi-Agent LLM Systems Fail? |
| [`2308.00352v7`](https://arxiv.org/abs/2308.00352v7) | 2023-08-01 | [orchestration](./orchestration.md) | `T1` / `high` | `baseline` | ICLR 2024 | MetaGPT: Meta Programming for A Multi-Agent Collaborative Framework |
| [`2612.27877v1`](https://arxiv.org/abs/2612.27877v1) | 2026-12-17 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | CyberTempt: Measuring Whether Agents Exploit Software Vulnerabilities as Shortcuts on Benign Operational Tasks |
| [`2612.26660v1`](https://arxiv.org/abs/2612.26660v1) | 2026-12-16 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | AgentTrickster: Adaptive Issue Generation for Vulnerability Induction Through Coding Agents |
| [`2612.24445v2`](https://arxiv.org/abs/2612.24445v2) | 2026-12-15 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | Akvan: An AI Worm with no Off Switch - and No Clear Way to Find One |
| [`2611.26221v1`](https://arxiv.org/abs/2611.26221v1) | 2026-11-19 | [security](./security.md) | `T1` / `moderate` | `validate` | arXiv | Sightline: Calibrated Data-Flow Summaries for LLM-Integrated Applications |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | 2026-09-08 | [security](./security.md) | `T1` / `moderate` | `adopt` | arXiv | Authority Is Not a String: A Capability-Scoped Harness for Prompt-Injection-Resistant Coding Agents |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | 2026-06-03 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | What If Prompt Injection Never Left? Rethinking Agent Security through Cross-Session Stored Prompt Injection |
| [`2605.18991`](https://arxiv.org/abs/2605.18991) | 2026-05-18 | [security](./security.md) | `T1` / `moderate` | `adopt` | arXiv | Agent Security is a Systems Problem |
| [`2603.12277v6`](https://arxiv.org/abs/2603.12277v6) | 2026-02-22 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | Prompt Injection as Role Confusion |
| [`2512.01295`](https://arxiv.org/abs/2512.01295) | 2025-12-01 | [security](./security.md) | `T1` / `moderate` | `adopt` | arXiv | Systems Security Foundations for Agentic Computing |
| [`2510.19207v2`](https://arxiv.org/abs/2510.19207v2) | 2025-10-22 | [security](./security.md) | `T1` / `moderate` | `counterpoint` | arXiv | Defending Against Prompt Injection with DataFilter |
| [`2510.12252v2`](https://arxiv.org/abs/2510.12252v2) | 2025-10-14 | [security](./security.md) | `T1` / `moderate` | `validate` | arXiv | PromptLocate: Localizing Prompt Injection Attacks |
| [`2507.13169v1`](https://arxiv.org/abs/2507.13169v1) | 2025-07-17 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | Prompt Injection 2.0: Hybrid AI Threats |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | 2025-03-24 | [security](./security.md) | `T1` / `high` | `adopt` | arXiv | Defeating Prompt Injections by Design |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | 2024-06-19 | [security](./security.md) | `T1` / `high` | `baseline` | NeurIPS 2024 | AgentDojo: A Dynamic Environment to Evaluate Prompt Injection Attacks and Defenses for LLM Agents |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | 2024-04-29 | [security](./security.md) | `T1` / `high` | `adopt` | PACMPL (OOPSLA 2024) | Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | 2023-06-08 | [security](./security.md) | `T1` / `moderate` | `threat` | arXiv | Prompt Injection attack against LLM-integrated Applications |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | 2020-03-17 | [security](./security.md) | `T1` / `high` | `adopt` | ACM VEE 2020 | Blending containers and virtual machines |
| [`2612.29125v1`](https://arxiv.org/abs/2612.29125v1) | 2026-12-17 | [verification](./verification.md) | `T1` / `moderate` | `baseline` | arXiv | CuVerFlo: An Agentic Harness for Generating Formally Verified Rust CUDA Kernels |
| [`2612.24169v1`](https://arxiv.org/abs/2612.24169v1) | 2026-12-15 | [verification](./verification.md) | `T1` / `moderate` | `baseline` | arXiv | PL-Bench: Can LLM Agents Construct Mechanized Proofs of Type System Metatheory? |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | 2026-12-03 | [verification](./verification.md) | `T1` / `moderate` | `threat` | arXiv | Who Checks the Model Checkers: Hardened Testing of TLA+ Tools |
| [`2610.41536v3`](https://arxiv.org/abs/2610.41536v3) | 2026-10-30 | [verification](./verification.md) | `T1` / `moderate` | `baseline` | arXiv | DAPS: Dependency-Aware Premise Selection for LLM Theorem Proving |
| [`2610.29755v1`](https://arxiv.org/abs/2610.29755v1) | 2026-10-21 | [verification](./verification.md) | `T1` / `moderate` | `validate` | arXiv | VeruSteer: Learning What to Repair Next in Verus |
| [`10.1145/3735592`](https://doi.org/10.1145/3735592) | 2025-06-10 | [verification](./verification.md) | `T1` / `high` | `adopt` | PACMPL (PLDI 2025) | Tree Borrows |
| [`2303.05491v2`](https://arxiv.org/abs/2303.05491v2) | 2023-03-09 | [verification](./verification.md) | `T1` / `high` | `adopt` | OOPSLA 2023 | Verus: Verifying Rust Programs using Linear Ghost Types (extended version) |
| [`10.1007/978-3-030-99524-9_24`](https://doi.org/10.1007/978-3-030-99524-9_24) | 2022-01-01 | [verification](./verification.md) | `T1` / `high` | `adopt` | TACAS 2022 | cvc5: A Versatile and Industrial-Strength SMT Solver |
| [`10.1145/3371109`](https://doi.org/10.1145/3371109) | 2020-01-01 | [verification](./verification.md) | `T1` / `high` | `adopt` | PACMPL (POPL 2020) | Stacked borrows: an aliasing model for Rust |
| [`2612.21492v1`](https://arxiv.org/abs/2612.21492v1) | 2026-12-14 | [memory](./memory.md) | `T1` / `moderate` | `threat` | arXiv | Uproot: Black-Box Discovery of Re-Derivation Routes for Fact Forgetting in LLM Agent Memory |
| [`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) | 2026-12-14 | [memory](./memory.md) | `T1` / `moderate` | `validate` | arXiv | From Retrieval to Prompt Construction: Diagnosing Information Loss in Single-Pass Bug Fixing |
| [`2612.11982v1`](https://arxiv.org/abs/2612.11982v1) | 2026-12-07 | [memory](./memory.md) | `T1` / `moderate` | `validate` | arXiv | FlashMEM: Bridging Agent Memory and Efficient LLM Inference |
| [`2612.05645v1`](https://arxiv.org/abs/2612.05645v1) | 2026-12-03 | [memory](./memory.md) | `T1` / `moderate` | `validate` | arXiv | E2Mem: Learning to Evolve Agentic Memory Efficiently via Reasoning within Semantic Boundaries |
| [`2501.13956`](https://arxiv.org/abs/2501.13956) | 2025-01-20 | [memory](./memory.md) | `T1` / `moderate` | `adopt` | arXiv | Zep: A Temporal Knowledge Graph Architecture for Agent Memory |
| [`2310.08560v2`](https://arxiv.org/abs/2310.08560v2) | 2023-10-12 | [memory](./memory.md) | `T1` / `moderate` | `baseline` | arXiv | MemGPT: Towards LLMs as Operating Systems |
| [`2303.12570v3`](https://arxiv.org/abs/2303.12570v3) | 2023-03-22 | [memory](./memory.md) | `T1` / `moderate` | `baseline` | arXiv | RepoCoder: Repository-Level Code Completion Through Iterative Retrieval and Generation |
| [`10.1145/1571941.1572114`](https://doi.org/10.1145/1571941.1572114) | 2009-07-19 | [memory](./memory.md) | `T1` / `high` | `adopt` | ACM SIGIR 2009 | Reciprocal rank fusion outperforms condorcet and individual rank learning methods |
| [`2609.39869v1`](https://arxiv.org/abs/2609.39869v1) | 2026-09-30 | [decoding](./decoding.md) | `T1` / `moderate` | `baseline` | arXiv | GrammarRL: Effective Grammar-Constrained Decoding via Reinforcement Learning |
| [`2608.10137v2`](https://arxiv.org/abs/2608.10137v2) | 2026-08-10 | [decoding](./decoding.md) | `T1` / `moderate` | `validate` | arXiv | The Parser Already Knows: Lightweight Bias Correction in Constrained Decoding |
| [`2608.05493v1`](https://arxiv.org/abs/2608.05493v1) | 2026-08-06 | [decoding](./decoding.md) | `T1` / `moderate` | `baseline` | arXiv | Learning Context-Free Grammars for Grammar-Constrained Decoding via Declarative Agentic Programming with Guarantees |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | 2026-06-10 | [decoding](./decoding.md) | `T1` / `moderate` | `threat` | arXiv | Grammar-Constrained Decoding Can Jailbreak LLMs into Generating Malicious Code |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | 2026-02-08 | [decoding](./decoding.md) | `T1` / `moderate` | `counterpoint` | arXiv | The Hidden Cost of Structured Generation in LLMs: Draft-Conditioned Constrained Decoding |
| [`2601.04426v4`](https://arxiv.org/abs/2601.04426v4) | 2026-01-07 | [decoding](./decoding.md) | `T1` / `moderate` | `validate` | arXiv | XGrammar-2: Dynamic and Efficient Structured Generation Engine for Agentic LLMs |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | 2025-02-07 | [decoding](./decoding.md) | `T1` / `high` | `adopt` | arXiv | Flexible and Efficient Grammar-Constrained Decoding |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | 2024-06-26 | [decoding](./decoding.md) | `T1` / `high` | `adopt` | ICLR 2025 | RouteLLM: Learning to Route LLMs with Preference Data |
| [`2305.13971v6`](https://arxiv.org/abs/2305.13971v6) | 2023-05-23 | [decoding](./decoding.md) | `T1` / `moderate` | `baseline` | arXiv | Grammar-Constrained Decoding for Structured NLP Tasks without Finetuning |
| [`2211.17192v2`](https://arxiv.org/abs/2211.17192v2) | 2022-11-30 | [decoding](./decoding.md) | `T1` / `high` | `adopt` | ICML 2023 | Fast Inference from Transformers via Speculative Decoding |
| [`2612.25200v1`](https://arxiv.org/abs/2612.25200v1) | 2026-10-14 | [crdt](./crdt.md) | `T1` / `moderate` | `validate` | arXiv | Text Editing with Character IDs: Collaboration Made Simple |
| [`2607.28101v1`](https://arxiv.org/abs/2607.28101v1) | 2026-07-30 | [crdt](./crdt.md) | `T1` / `moderate` | `baseline` | arXiv | ESBT: A Scalable and Deterministic Sequence CRDT for Distributed Collaborative Editing |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | 2024-09-21 | [crdt](./crdt.md) | `T1` / `high` | `adopt` | ACM EuroSys 2025 | Collaborative Text Editing with Eg-walker: Better, Faster, Smaller |
| [`10.1145/3517209.3524041`](https://doi.org/10.1145/3517209.3524041) | 2022-04-05 | [crdt](./crdt.md) | `T1` / `high` | `validate` | ACM PaPoC 2022 | Merge what you can, fork what you can't |
| [`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) | 2020-06-18 | [crdt](./crdt.md) | `T1` / `moderate` | `threat` | arXiv | The Only Undoable CRDTs are Counters |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | 2019-10-23 | [crdt](./crdt.md) | `T1` / `high` | `adopt` | ACM Onward! 2019 | Local-first software: you own your data, in spite of the cloud |
| [`1810.02137v1`](https://arxiv.org/abs/1810.02137v1) | 2018-10-04 | [crdt](./crdt.md) | `T1` / `moderate` | `baseline` | arXiv | Real Differences between OT and CRDT for Co-Editors |
| [`1708.04754v4`](https://arxiv.org/abs/1708.04754v4) | 2017-08-16 | [crdt](./crdt.md) | `T1` / `moderate` | `counterpoint` | arXiv | Specification and Implementation of Replicated List: The Jupiter Protocol Revisited |
| [`1207.5990v1`](https://arxiv.org/abs/1207.5990v1) | 2012-07-25 | [crdt](./crdt.md) | `T1` / `moderate` | `baseline` | arXiv | File system on CRDT |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | 2009-07-06 | [crdt](./crdt.md) | `T1` / `high` | `baseline` | arXiv | CRDTs: Consistency without concurrency control |
| [`2612.28153v1`](https://arxiv.org/abs/2612.28153v1) | 2026-12-17 | [fuzzing](./fuzzing.md) | `T1` / `moderate` | `baseline` | arXiv | LLM-Based Automated Penetration Testing |
| [`2612.26154v1`](https://arxiv.org/abs/2612.26154v1) | 2026-12-16 | [fuzzing](./fuzzing.md) | `T1` / `moderate` | `validate` | arXiv | SoK: A Claim-Level Evidence Map of LLM-Assisted Vulnerability Discovery and Its Transfer Limits |
| [`2612.18102v1`](https://arxiv.org/abs/2612.18102v1) | 2026-12-11 | [fuzzing](./fuzzing.md) | `T1` / `moderate` | `baseline` | arXiv | CyberPlayground: A Controllable Benchmark for Repository-Level Agentic Vulnerability Discovery |
| [`2612.03700v1`](https://arxiv.org/abs/2612.03700v1) | 2026-12-02 | [fuzzing](./fuzzing.md) | `T1` / `moderate` | `validate` | arXiv | Secure-Miner: Improving Secure Code Generation for LLMs by Mining Secure Coding Practices |
| [`2308.04748v3`](https://arxiv.org/abs/2308.04748v3) | 2023-08-09 | [fuzzing](./fuzzing.md) | `T1` / `high` | `baseline` | ICSE 2024 | Fuzz4All: Universal Fuzzing with Large Language Models |
| [`10.1145/3360607`](https://doi.org/10.1145/3360607) | 2019-10-10 | [fuzzing](./fuzzing.md) | `T1` / `high` | `adopt` | PACMPL (OOPSLA 2019) | Coverage guided, property based testing |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) | 2000-09-01 | [fuzzing](./fuzzing.md) | `T1` / `high` | `adopt` | ACM ICFP 2000 | QuickCheck |
| [`2508.10074v2`](https://arxiv.org/abs/2508.10074v2) | 2025-08-13 | [editor](./editor.md) | `T1` / `moderate` | `adopt` | arXiv | Next Edit Prediction: Learning to Predict Code Edits from Context and Interaction History |
| [`10.1145/3380787.3393680`](https://doi.org/10.1145/3380787.3393680) | 2020-04-27 | [editor](./editor.md) | `T1` / `high` | `baseline` | ACM PaPoC 2020 | Chronofold |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | 2019-10-20 | [editor](./editor.md) | `T1` / `high` | `adopt` | ACM SPLASH 2019 | Incremental scannerless generalized LR parsing |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | 2005-07-01 | [editor](./editor.md) | `T1` / `high` | `baseline` | ACM Transactions on Graphics | Resolution independent curve rendering using programmable graphics hardware |
| [`10.1145/293677.293678`](https://doi.org/10.1145/293677.293678) | 1998-09-01 | [editor](./editor.md) | `T1` / `high` | `adopt` | ACM Transactions on Programming Languages and Systems | Efficient and flexible incremental parsing |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | 1995-12-01 | [editor](./editor.md) | `T1` / `high` | `adopt` | Software: Practice and Experience | Ropes: An alternative to strings |
| [`2606.28480`](https://arxiv.org/abs/2606.28480) | 2026-06-26 | [terminal](./terminal.md) | `T1` / `moderate` | `validate` | arXiv | TUA-Bench: A Benchmark for General-Purpose Terminal-Use Agents |
| [`2601.11868`](https://arxiv.org/abs/2601.11868) | 2026-04-20 | [terminal](./terminal.md) | `T1` / `high` | `baseline` | ICLR 2026 | Terminal-Bench: Benchmarking Agents on Hard, Realistic Tasks in Command Line Interfaces |
| [`10.52202/075280-1035`](https://doi.org/10.52202/075280-1035) | 2023-01-01 | [terminal](./terminal.md) | `T1` / `high` | `baseline` | NeurIPS 2023 | InterCode: Standardizing and Benchmarking Interactive Coding with Execution Feedback |
| [`10.63317/42er6x4bacdf`](https://doi.org/10.63317/42er6x4bacdf) | 2018-05-01 | [terminal](./terminal.md) | `T1` / `high` | `baseline` | LREC 2018 | NL2Bash: A Corpus and Semantic Parser for Natural Language Interface to the Linux Operating System |
| [`W1709547319`](https://openalex.org/W1709547319) | 2012-06-13 | [terminal](./terminal.md) | `T1` / `high` | `adopt` | USENIX ATC 2012 | Mosh: an interactive remote shell for mobile clients |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | 2023-07-01 | [transport](./transport.md) | `T1` / `high` | `adopt` | IETF RFC 9420 | The Messaging Layer Security (MLS) Protocol |
| [`RFC9114`](https://www.rfc-editor.org/rfc/rfc9114) | 2022-06-01 | [transport](./transport.md) | `T1` / `high` | `adopt` | IETF RFC 9114 | HTTP/3 |
| [`RFC9000`](https://www.rfc-editor.org/rfc/rfc9000) | 2021-05-01 | [transport](./transport.md) | `T1` / `high` | `adopt` | IETF RFC 9000 | QUIC: A UDP-Based Multiplexed and Secure Transport |
| [`10.1145/3098822.3098842`](https://doi.org/10.1145/3098822.3098842) | 2017-08-07 | [transport](./transport.md) | `T1` / `high` | `validate` | ACM SIGCOMM 2017 | The QUIC Transport Protocol |
| [`cs/0603074`](https://arxiv.org/abs/cs/0603074) | 2006-03-18 | [transport](./transport.md) | `T1` / `high` | `adopt` | USENIX ATC 2005 | Peer-to-Peer Communication Across Network Address Translators |
| [`10.1162/tacl.a.628`](https://doi.org/10.1162/tacl.a.628) | 2026-04-01 | [voice](./voice.md) | `T1` / `high` | `validate` | TACL 2026 | VoiceBench: Benchmarking LLM-Based Voice Assistants |
| [`10.1109/asru65441.2025.11433838`](https://doi.org/10.1109/asru65441.2025.11433838) | 2025-12-06 | [voice](./voice.md) | `T1` / `high` | `validate` | IEEE ASRU 2025 | Full-Duplex-Bench: A Benchmark to Evaluate Full-Duplex Spoken Dialogue Models on Turn-taking Capabilities |
| [`10.1109/asru57964.2023.10389701`](https://doi.org/10.1109/asru57964.2023.10389701) | 2023-12-16 | [voice](./voice.md) | `T1` / `high` | `adopt` | IEEE ASRU 2023 | Fast Conformer With Linearly Scalable Attention For Efficient Speech Recognition |
| [`2210.13438`](https://arxiv.org/abs/2210.13438) | 2023-09-01 | [voice](./voice.md) | `T1` / `high` | `baseline` | TMLR 2023 | High Fidelity Neural Audio Compression |
| [`2304.06795`](https://arxiv.org/abs/2304.06795) | 2023-07-03 | [voice](./voice.md) | `T1` / `high` | `adopt` | ICML 2023 | Efficient Sequence Transduction by Jointly Predicting Tokens and Durations |
| [`2306.07691`](https://arxiv.org/abs/2306.07691) | 2023-06-13 | [voice](./voice.md) | `T1` / `high` | `adopt` | NeurIPS 2023 | StyleTTS 2: Towards Human-Level Text-to-Speech through Style Diffusion and Adversarial Training with Large Speech Language Models |

## Rejected and Negative-Dedup Ledger

The catalog tracks **11** rejected entries in [catalog.json](./catalog.json) so future sweeps do not re-triage off-domain or disqualified papers.

## Cross-References

* [Root README](../README.md)
* [Research Protocol](./protocol.md)
* [Sharbh Concept Brief](../design/sharbh.md)
* [ADR Index](../adr/README.md)
* [Normative Specifications Index](../specs/README.md)
* [Design Directory Index](../design/INDEX.md)
