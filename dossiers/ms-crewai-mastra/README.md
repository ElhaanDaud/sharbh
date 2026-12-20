# MS Agent Framework / CrewAI / Mastra

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [microsoft/agent-framework](https://github.com/microsoft/agent-framework) | [crewAIInc/crewAI](https://github.com/crewAIInc/crewAI) | [mastra-ai/mastra](https://github.com/mastra-ai/mastra)
* **Access & License:** Cores **MIT / Apache-2.0** (CrewAI cloud and governance tiers **Proprietary**; Mastra `ee/` directory carries a **Proprietary Enterprise License** — open-core split)
* **Language / Stack:** **.NET (C#) / Python / TypeScript (Node.js)**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MS Agent Framework / CrewAI / Mastra**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `microsoft/agent-framework + crewAIInc/crewAI + mastra-ai/mastra` | cores `MIT/Apache-2.0` (`ee/` + cloud `Proprietary`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Framework runners (`crewai run`, `mastra dev`) launch backend agents and workflows. |
| **TUI** | None | Target backend web/enterprise apps rather than terminal ADE surfaces. |
| **Desktop GUI** | None | No native desktop ADE ships. |
| **IDE** | None | Consumed as application libraries, not embedded editor shells. |
| **Web** | Partial | Mastra Studio and CrewAI Enterprise expose browser dashboards for traces and flows. |
| **Mobile** | None | Backend API consumers only. |
| **Tablet** | None | Same backend-only model. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Microsoft Agent Framework (`microsoft/agent-framework`):** Merges AutoGen multi-agent group conversations with Semantic Kernel DI, plugin loaders, and OpenTelemetry tracing for `.NET` and Python teams.
* **CrewAI (`crewAIInc/crewAI`):** Combines role-playing persona "crews" with deterministic event-driven "Flows" in Python alongside proprietary CrewAI Enterprise cloud governance.
* **Mastra (`mastra-ai/mastra`):** Full-stack Node.js/TypeScript framework bundling workflows, RAG pipelines, memory, evals, and local studio — while gating enterprise features inside `ee/` under a proprietary license.
* **Disqualification rationale:** Non-Rust heavy enterprise runtimes (`.NET`, Python, Node.js), open-core `ee/` license boundaries, and verbose persona-role orchestration conflict directly with Sharbh's `<50 MB` pure-Rust `MIT` ADE kernel.

---

## Core Concepts and Technical Mechanisms

* **Consolidated conversation + DI (`MS Agent Framework`):** Bridges chat-loop multi-agent graphs with typed enterprise dependency injection and telemetry pipelines.
* **Role-persona crews + Flows (`CrewAI`):** Assigns natural-language backstories/goals to multiple personas wired inside Python event workflows.
* **All-in-one TS web stack (`Mastra`):** Co-locates prompt workflows, vector RAG, evaluation suites, and a local browser playground inside one Node.js monorepo.

```mermaid
flowchart LR
    Task["Enterprise App Task"] --> Fw{"Framework (Non-Rust)"}
    Fw --> Ms["MS Agent Framework (.NET / Python)"]
    Fw --> Crew["CrewAI (Python Crews + Flows)"]
    Fw --> Mas["Mastra (Node.js/TS + Proprietary ee/)"]
    Ms --> Cloud["Enterprise Cloud / Telemetry"]
    Crew --> Cloud
    Mas --> Cloud
```

---

## Empirical Metrics and Benchmarks

* **Runtime idle RSS vs. `srxd`:** `.NET` CLR, Python interpreter, and Node.js/Mastra runtimes carry substantially higher baseline memory than Sharbh's `<50 MB` pure-Rust target (`Unmeasured` head-to-head in Sharbh CI).
* **Persona-prompt token overhead:** Multi-agent role backstories and inter-persona chatter add token overhead versus deterministic single-turn Rust Task DAG nodes (`Unmeasured`).
* **Cold-start latency:** Exact startup timings across CLR, Python virtualenvs, and Node.js bundles remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Open-core `ee/` license traps:** Mixing permissive core packages with proprietary `ee/` enterprise modules creates clean-room license boundary risk.
* **Persona-loop fragility:** Verbose role-playing crews stall, loop, or drift during deterministic repository refactoring and compiler-error repair.
* **Heavy supply-chain footprint:** Large npm, PyPI, and NuGet dependency graphs enlarge audit scope outside Sharbh's strict Cargo allowlist.
* **No OS sandboxing built in:** Shell, filesystem, and HTTP plugins assume external containerization rather than native `Landlock`/`seccomp` or Seatbelt enforcement.

---

## Architectural Trade-offs and Limitations

* **Wrong deployment target:** Built for hosted backend microservices and web apps, not offline single-binary developer ADEs.
* **Zero ADE primitives:** Missing CoW worktrees, `ChangeId` provenance, `ropey` buffers, `Tree-sitter`/`SCIP` indexes, and Refinery merge queues.
* **Cloud governance upsell:** Enterprise audit/RBAC features sit behind closed SaaS paywalls.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Practical scaffolding for teams building enterprise customer-service or backend web agents inside `.NET`, Python, or TypeScript stacks.
* Event-driven `Flows` (`CrewAI`) and unified DI/telemetry (`MS Agent Framework`) show the value of separating deterministic control edges from LLM calls.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's workspace, runtime, and interop defaults due to non-Rust runtimes and open-core `ee/` boundaries (`ADR-0001`, `ADR-0006`).
* **Lean pure-Rust replacement (`srx-kernel` + `srx-agent`):** Implements deterministic Task DAG IR workflows, explicit single-lease worker dispatch, and native `rmcp` tool execution in `<50 MB` `MIT` Rust with zero persona chatter (`ADR-0002`, `ADR-0003`, `ADR-0005`, `FF-AGT-002`).
* **Full OSS security parity:** Ships `Cedar` RBAC, `srx-sandbox`, and hash-chained `srx-audit.db` directly in `MIT` core rather than gating governance inside `ee/` (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed `.NET`, Python, or Node.js enterprise agent frameworks inside Sharbh.
* Never adopt open-core `ee/` splits that lock audit or RBAC features behind proprietary licenses.
* Never waste token budgets on verbose role-playing personas for deterministic code edits.

---

## Primary Sources

* [microsoft/agent-framework Repository](https://github.com/microsoft/agent-framework)
* [crewAIInc/crewAI Repository](https://github.com/crewAIInc/crewAI)
* [mastra-ai/mastra Repository](https://github.com/mastra-ai/mastra)

---

## Cross-References

* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8B, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
