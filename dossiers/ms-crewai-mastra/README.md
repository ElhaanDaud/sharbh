# MS Agent Framework / CrewAI / Mastra

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [microsoft/agent-framework](https://github.com/microsoft/agent-framework) | [crewAIInc/crewAI](https://github.com/crewAIInc/crewAI) | [mastra-ai/mastra](https://github.com/mastra-ai/mastra)
* **Access & License:** Cores **MIT / Apache-2.0** (CrewAI cloud and governance tiers **Proprietary**; Mastra `ee/` directory carries a **Proprietary Enterprise License** — open-core split)
* **Language / Stack:** **.NET (C#) / Python / TypeScript (Node.js)**
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MS Agent Framework / CrewAI / Mastra**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/agent-framework` | SPDX `MIT` | release `python-1.29.0` | stars `445` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Mastra (`mastra-ai/mastra`):** Full-stack Node.js/TypeScript framework bundling workflows, RAG pipelines, memory, evals, and local studio while gating enterprise features inside `ee/` under a proprietary license.
* **Disqualification rationale:** Non-Rust heavy enterprise runtimes (`.NET`, Python, Node.js), open-core `ee/` license boundaries, and verbose persona-role orchestration conflict directly with Sharbh's `<50 MB` pure-Rust `MIT` ADE kernel.

---

## Core Concepts & Technical Mechanisms

This composite dossier covers three cross-language enterprise agent frameworks (`microsoft/agent-framework`, `crewAIInc/crewAI`, and `mastra-ai/mastra`) built for hosted `.NET`, `Python`, and `Node.js` applications rather than offline pure-Rust ADEs.

* **Consolidated conversation + DI (`MS Agent Framework`):** Bridges `AutoGen` chat-loop multi-agent graphs with typed `Semantic Kernel` dependency injection and `OpenTelemetry` tracing.
* **Plugin loaders (`.NET` / `Python`):** Exposes enterprise service adapters and tool wrappers behind cross-language framework abstractions.
* **Role-persona crews (`CrewAI`):** Assigns natural-language backstories and goals to multiple `Python` agent personas collaborating via prompt loops.
* **Deterministic event-driven `Flows` (`CrewAI`):** Separates structured state transitions from open-ended LLM calls inside `crewai run` workflows.
* **All-in-one TS web stack (`Mastra`):** Co-locates workflows, vector `RAG`, memory, evals, and `Mastra Studio` browser playground inside one `Node.js` monorepo (`mastra dev`).
* **Open-core `ee/` license split:** `Mastra` keeps enterprise modules inside `ee/` under a proprietary license; `CrewAI` gates cloud governance behind proprietary SaaS.
* **Large cross-ecosystem dependency trees:** Pulls heavy `NuGet`, `PyPI`, and `npm` graphs outside Sharbh's strict Cargo allowlist.
* **Externalized sandboxing assumptions:** Shell, filesystem, and `HTTP` plugins rely on external containers rather than native `Landlock`/`seccomp` or `Seatbelt`.
* **Missing ADE/VCS primitives:** Ships no `CoW` worktrees, `ChangeId` provenance, `ropey` buffers, `tree-sitter`/`SCIP` indexes, or `Refinery` merge queues.
* **Target mismatch:** Built for cloud microservices and web backends instead of single-binary `<50 MB` local-first developer tooling (`srxd`).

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

## Release Notes and Feature Evolution

* **`MS Agent Framework` consolidation:** Merged `AutoGen` multi-agent group conversations with `Semantic Kernel` DI and `OpenTelemetry` pipelines.
* **`CrewAI` Flows + Enterprise:** Added event-driven `Flows` alongside proprietary cloud governance tiers.
* **`Mastra` open-core split (verified `2026-12-20`):** Shipped workflows, `RAG`, evals, and `Mastra Studio` while gating enterprise features inside proprietary `ee/`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Runner | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `crewai run` | CLI | Launches Python crews and event Flows | Pure-Rust `srx-kernel` Task DAG runner |
| `mastra dev` | CLI / Web | Starts Node.js dev server + Studio UI | Native `srx-ui` + `<50 MB` `srxd` |
| `ee/` directory | Mastra | Proprietary enterprise license boundary | All RBAC/audit shipped inside `MIT` core |
| `OpenTelemetry` hooks | MS Framework | Enterprise cloud trace export | Local sanitized `AdeSpanEvent` (`OTLP`) |
| `NuGet` / `PyPI` / `npm` | Runtime | Non-Rust heavy dependency ecosystems | Pure-Rust `Cargo` allowlist (`MIT`) |

---

## Developer Workflow Analysis

1. **Choose ecosystem:** Team selects `.NET`/`Python` (`MS Agent Framework`), `Python` (`CrewAI`), or `Node.js`/`TypeScript` (`Mastra`).
2. **Author graph/crew:** Developer defines personas, plugins, `Flows`, or `RAG` steps and starts `crewai run` or `mastra dev`.
3. **Add enterprise governance:** Teams hit open-core `ee/` or SaaS paywalls for RBAC, cloud audit, and fleet controls.
4. **Sharbh approach:** Ships deterministic Task DAG IR (`srx-kernel`), single-lease dispatch, `rmcp` tools, `Cedar` RBAC, `srx-sandbox`, and hash-chained `srx-audit.db` directly in `MIT` Rust.

---

## Empirical Metrics and Benchmarks

* **Runtime idle RSS vs. `srxd`:** `.NET` `CLR`, `Python` interpreter, and `Node.js`/`Mastra` runtimes carry substantially higher baseline memory than Sharbh's `<50 MB` pure-Rust target (`Unmeasured` head-to-head in Sharbh CI).
* **Persona-prompt token overhead:** Multi-agent role backstories and inter-persona chatter add token overhead versus deterministic single-turn Rust Task DAG nodes (`Unmeasured`).
* **Cold-start latency:** Exact startup timings across `CLR`, `Python` virtualenvs, and `Node.js` bundles remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Open-core `ee/` license traps:** Mixing permissive core packages with proprietary `ee/` enterprise modules creates clean-room license boundary risk.
* **Persona-loop fragility (pain point):** Verbose role-playing crews stall, loop, or drift during deterministic repository refactoring and compiler-error repair.
* **Heavy supply-chain footprint (pain point):** Large `npm`, `PyPI`, and `NuGet` dependency graphs enlarge audit scope outside Sharbh's strict Cargo allowlist.
* **No OS sandboxing built in:** Shell, filesystem, and `HTTP` plugins assume external containerization rather than native `Landlock`/`seccomp` or `Seatbelt` enforcement.
* **CVEs and advisories:** Composite multi-repo entry; specific package CVE counts across `NuGet`/`PyPI`/`npm` remain `Unmeasured` without per-lockfile auditing.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong enterprise adoption scaffolding for `.NET`, `Python`, and `TS` web backends; `CrewAI Flows` and `MS` DI separate control edges from LLM calls. |
| **Weaknesses** | Non-Rust heavy runtimes (`CLR`/`Python`/`Node.js`); open-core proprietary `ee/` and SaaS governance splits; zero ADE/VCS primitives; persona token tax. |
| **Opportunities** | Applying deterministic control-edge separation (`Flows` / DI) directly inside `<50 MB` pure-Rust `srx-kernel` Task DAG IR with full `MIT` governance. |
| **Threats** | Accidental proprietary `ee/` license contamination and sprawling `npm`/`PyPI`/`NuGet` supply-chain vulnerabilities. |

### Strategic Takeaways

* **SO:** Implement deterministic Task DAG IR, single-lease worker dispatch, and native `rmcp` execution in `<50 MB` pure-Rust `MIT` (`FF-AGT-002`).
* **WO:** Ship `Cedar` RBAC, `srx-sandbox`, and hash-chained `srx-audit.db` directly in `MIT` core—zero `ee/` paywalls.
* **ST:** Exclude `.NET`, `Python`, and `Node.js` agent frameworks and proprietary `ee/` directories strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Never burn tokens on role-playing persona chatter for deterministic compiler-verified code edits.

---

## Competitive Positioning and TCO

| Dimension | `MS / CrewAI / Mastra` | Hosted Enterprise SaaS | `Sharbh` (`srx-kernel`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Open-core (`ee/` / cloud closed) | Per-seat / usage SaaS | `MIT` core (`$0`) | Zero `ee/` split |
| **Idle Footprint** | `CLR` / `Python` / `Node.js` | Managed cloud cluster | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Manual local setup | `0%` cloud SaaS | Full `AirgapLocal` default | Local-first |
| **Governance / RBAC** | Gated in `ee/` / Enterprise | Paid enterprise tier | Built-in `Cedar` + audit DB | Included in `MIT` |
| **Sharbh Status** | **Disqualified** | Excluded SaaS | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Backend Enterprise Dev** | Wire LLM calls into web microservices. | Outside local ADE/VCS scope. | High inside existing `.NET`/`TS` stacks. | Keep backend frameworks outside Sharbh. |
| **ADE Platform Lead** | Orchestrate deterministic code edits. | Persona chatter wastes tokens and drifts. | Low; adopt typed DAG IR. | `srx-kernel` + `rmcp` + `srx-oracle`. |
| **Compliance Officer** | Avoid proprietary `ee/` audit traps. | Open-core split blurs OSS rights. | Zero; excluded from Cargo graph. | Full `MIT` `Cedar` + `srx-audit.db`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue plugin mimics trusted service tool. | DI/plugin registration. | `sigstore` + fail-closed `Cedar` policy. |
| **Tampering** | Role-play loop rewrites unintended repo files. | External containers only. | CoW worktree + `srx-sandbox` jail. |
| **Repudiation** | Missing audit trail without paid `ee/` tier. | Basic stdout / OTLP. | Built-in hash-chained `srx-audit.db`. |
| **Information Disclosure** | Prompt sends enterprise data to SaaS trace UI. | Self-host option (partial). | `AirgapLocal` + `srx-redact` masking. |
| **Denial of Service** | Infinite inter-persona crew debate burns budget. | Manual max-iteration flags. | `5` persistent SQLite circuit breakers. |
| **Elevation of Privilege** | Unsandboxed `Python`/`Node` tool runs shell. | Manual Docker config. | Kernel `Landlock`/`Seatbelt` default. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Open-core `ee/` license boundary breach** | Critical | Low | Legal compliance exposure | License audit | Keep strict `MIT`-only Cargo allowlist. |
| **Unbounded persona-crew token burn** | High | High | Cost spike with no patch | Token budget cap | Deterministic Task DAG + circuit breakers. |
| **Supply-chain CVE in `npm`/`PyPI`/`NuGet`** | High | High | Host or backend compromise | Lockfile scan | Zero non-Rust framework deps in `srxd`. |
| **Unsandboxed plugin shell execution** | Critical | Medium | Host file/secret loss | OS audit | Mandatory `srx-sandbox` confinement. |
| **Enterprise RBAC locked behind SaaS tier** | Medium | High | Incomplete self-hosted audit | Feature review | Built-in `MIT` `Cedar` + `srx-audit.db`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise `.NET`, `Python`, and `Node.js` backend engineering teams building hosted multi-agent web services and workflow APIs. |
| **Positioning & Messaging** | Covers 3 repos (`microsoft/agent-framework` `445` stars, `crewAIInc/crewAI`, `mastra-ai/mastra`) pitched as production orchestration SDKs with Flows, DI, and Studio UIs. |
| **Distribution & Acquisition Channels** | Acquires developers through `NuGet`, `PyPI`, `npm`, GitHub open-core repositories, `Mastra Studio` web UI, and cloud enterprise onboarding portals. |
| **Pricing, Packaging & Monetization** | Uses an open-core split: `MIT`/`Apache-2.0` base packages vs proprietary `Mastra` `ee/` modules and `CrewAI Enterprise` cloud tiers (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Lands developers with `crewai run` or `mastra dev`, then monetizes when teams require RBAC, trace governance, and fleet controls. |
| **Ecosystem, Partnerships & Moats** | Anchors teams inside `Microsoft` `CLR`/`Semantic Kernel`, `PyPI` agent tools, and `TypeScript` `RAG`/eval bundles outside pure-Rust graphs. |
| **Retention, Expansion & Risks** | Expands via enterprise SaaS lock-in; proprietary `ee/` license splits, `CLR`/`Python`/`Node.js` memory weight, and persona-loop token burn drive ADE churn. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Eliminate `Mastra` `ee/` proprietary license risk, `CrewAI` SaaS paywalls, and heavy `NuGet`/`PyPI`/`npm` supply-chain exposure (`ADR-0001`, `ADR-0006`).
* **Migration path to `MIT` Rust crates:** Replace persona-crew chatter and non-Rust runners with deterministic Task DAG IR in `srx-kernel` and `srx-agent` (`ADR-0002`, `FF-AGT-002`). Run `<50 MB` `srxd`, `rmcp`, `Cedar` RBAC, `srx-sandbox`, and `srx-audit.db` (`ADR-0001`–`ADR-0008`).
* **Auditability & governance counter-messaging:** Unlike open-core stacks that gate RBAC and audit logs behind paid `ee/` tiers, Sharbh ships complete `Cedar` policies and hash-chained `srx-audit.db` receipts inside `MIT` core.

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
