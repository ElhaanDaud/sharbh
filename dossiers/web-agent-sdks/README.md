# Web and Multi-Language Agent SDKs

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory, QA, SRE, Eval, and AI Languages (Track 8B)
* **Access & License:** Permissive `MIT` and `Apache-2.0` (several entries omit a license field in harvest data)
* **Language / Stack:** TypeScript, Python, Ruby, and Jupyter Notebooks across cloud edge workers, pipeline engines, and evolutionary optimizers
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [vercel/ai](https://github.com/vercel/ai) | [deepset-ai/haystack](https://github.com/deepset-ai/haystack) | [cloudflare/agents](https://github.com/cloudflare/agents) | [algorithmicsuperintelligence/openevolve](https://github.com/algorithmicsuperintelligence/openevolve)
* **Scope:** 25 repositories for web agent SDKs, enterprise harnesses, and optimization frameworks
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/ai` | SPDX `NOASSERTION` | release `@ai-sdk/zai@3.0.74` | stars `28,672` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | TrueForge, ACE, and several Python frameworks ship CLI entry points. |
| **TUI** | None | None of these SDKs ships a persistent terminal multiplexer UI. |
| **Desktop GUI** | None | No entry ships a native Rust or OS desktop IDE. |
| **IDE** | None | No entry ships an integrated code editor with native LSP and diff stacks. |
| **Web** | Partial | Vercel AI SDK, Cloudflare Agents, VibeSDK, and TrueForge expose web UIs or HTTP APIs. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Durable edge hibernation (`cloudflare/agents`):** Suspends stateful WebSocket agents inside Cloudflare Durable Objects between turns to trim idle compute spend.
* **UI stream primitives (`vercel/ai`):** Standardizes provider-agnostic streaming tool calls and structured responses for React/Next.js web apps.
* **Evolutionary code search (`openevolve`, `gepa`):** Applies reflective text feedback and AlphaEvolve-style loops to mutate candidate prompts and algorithms automatically.
* **Signed A2A envelopes (`agentmessaging/protocol`):** Signs agent-to-agent messages with Ed25519 envelopes for cross-provider delivery proofs.

---

## Core Concepts and Technical Mechanisms

This group tracks 25 non-Rust agent SDKs, edge runtimes, enterprise harnesses, and optimization loops. Sharbh studies their abstractions and supersedes them with a single typed Rust runtime.

```mermaid
flowchart LR
    Task["Web / Edge Agent Task"] --> Class{"Runtime Pattern"}
    Class --> UiSdk["UI Stream SDK (Vercel AI / VoltAgent)"]
    Class --> Edge["Stateful Edge (Cloudflare Agents / Checkfu)"]
    Class --> Pipe["RAG & Harness (Haystack / Agno / TrueForge)"]
    Class --> Opt["Evolution & RL (OpenEvolve / GEPA / rLLM)"]
    UiSdk --> App["Hosted Web / API Surface"]
    Edge --> App
    Pipe --> App
    Opt --> App
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Vercel AI SDK** | `vercel/ai` | Unverified (not in harvest) | TypeScript | Standardizes provider-agnostic model calls, tool loops, and UI stream primitives. | `awesome-ade.md` |
| **Agno** | `agno-agi/agno` | Unverified (not in harvest) | Python | Combines agent execution, memory, knowledge stores, and a platform control plane. | `awesome-ade.md`, `awesome-production-agentic-systems.md` |
| **VoltAgent** | `voltagent/voltagent` | Unverified (not in harvest) | TypeScript | Embeds LLM trace capture and eval hooks inside the core agent framework. | `awesome-ade.md` |
| **Cloudflare Agents** | `cloudflare/agents` | Unverified (not in harvest) | TypeScript, Durable Objects | Runs stateful edge agents with turn hibernation, WebSockets, and scheduled wake-ups. | `awesome-ade.md` |
| **TrueForge** | `truefoundry/trueforge` | Unverified (not in harvest) | TypeScript, HTTP | Owns the execution loop with OAuth MCP, Git skills, deferred tools, and compaction. | `awesome-ade.md` |
| **Haystack** | `deepset-ai/haystack` | `Apache-2.0` | Python | Connects modular RAG, retrieval, routing, memory, and agent pipelines explicitly. | `topic-ai-design.json` (27,282 stars) |
| **VibeSDK** | `cloudflare/vibesdk` | `MIT` | TypeScript | Supplies a Cloudflare starter SDK for web app generation workflows. | `awesome-vibe-coding.md`, `topic-coding-agent.json` (5,508 stars) |
| **CUGA Agent** | `cuga-project/cuga-agent` | `Apache-2.0` | Python | Runs an enterprise harness with web, API, OpenAPI, MCP, and policy controls. | `topic-coding-agent.json` (1,221 stars) |
| **ACE** | `cs3b/ace` | `MIT` | Ruby | Provides modular CLI gems with uniform interfaces for both humans and agents. | `topic-ade.json` (3 stars) |
| **OpenEvolve** | `algorithmicsuperintelligence/openevolve` | `Apache-2.0` | Python | Implements an open evolutionary code search loop modeled on AlphaEvolve. | `topic-coding-agent.json` (8,067 stars) |
| **GEPA** | `gepa-ai/gepa` | `MIT` | Python, Jupyter | Optimizes prompts and code candidates through reflective text-feedback loops. | `topic-coding-agent.json` (7,903 stars) |
| **rLLM** | `rllm-org/rllm` | `Apache-2.0` | Python | Supplies reinforcement-learning pipelines for post-training LLM agents and tools. | `topic-coding-agent.json` (5,958 stars) |
| **Agent Messaging Protocol** | `agentmessaging/protocol` | `Apache-2.0` | Mixed | Open standard for agent-to-agent messaging with Ed25519-signed envelopes, federation across providers, and delivery that must be proven rather than... | `awesome-agent-orchestrators.md` (43 stars) |
| **Checkfu** | `checkfu/checkfu` | `Apache-2.0` | TypeScript | Open-source managed agents for any harness, running in your own Cloudflare account: one-command deploy with an API, MCP server, and dashboard. Built on... | `awesome-agent-orchestrators.md` (6 stars) |
| **DCC-MCP Core** | `dcc-mcp/dcc-mcp-core` | `MIT` | Rust | Rust/Python control plane that connects AI agents to Blender, Maya, Houdini, Unreal, Unity and other creative software through MCP and REST, with a... | `awesome-agent-orchestrators.md` (85 stars) |
| **AIWG** | `jmagly/aiwg` | `MIT` | TypeScript | Deploys versioned agents, skills, rules, and governed workflows into the native project paths used by Claude Code, Codex, Copilot, Cursor, and other... | `awesome-agent-orchestrators.md` (238 stars) |
| **LazyMind** | `LazyAGI/LazyMind` | `Apache-2.0` | Go | Self-hosted Skill runtime for Codex and DeepSeek Harness, with persisted workflow state, review checkpoints, and artifacts. | `awesome-agent-orchestrators.md` (1,107 stars) |
| **MAIster** | `maister-dev/maister` | `MIT` | TypeScript | Self-hosted control plane with version-pinned workflow packages and role-based platform agents for triage, review, and knowledge maintenance. Runs... | `awesome-agent-orchestrators.md` (11 stars) |
| **Mnemoverse** | `mnemoverse/mcp-memory-server` | `MIT` | TypeScript | Hosted memory engine over MCP: decisions, preferences, and lessons follow an agent between sessions and tools, and recall re-ranks from reported... | `awesome-agent-orchestrators.md` (30 stars) |
| **Open Multi-Agent** | `open-multi-agent/open-multi-agent` | `MIT` | TypeScript | TypeScript-native runtime where a coordinator turns a goal into a task DAG and a deterministic scheduler runs specialized agents, with approvals... | `awesome-agent-orchestrators.md` (7,117 stars) |
| **/call-me (CallMeMCP)** | `radres/call-me` | `MIT` | JavaScript | Lets Claude Code, Codex, Gemini CLI, Hermes, or any MCP client ring or text your own iPhone or Android phone and get your spoken answer back as text... | `awesome-agent-orchestrators.md` (52 stars) |
| **RocketRide** | `rocketride-org/rocketride-server` | `MIT` | Python | AI meta-harness with an enterprise-grade runtime built on C++, for companies and pro-builders building durable AI at production scale. Runs CrewAI... | `awesome-agent-orchestrators.md` (19,832 stars) |
| **House Party Protocol** | `rusharlabs/house-party-protocol` | `MIT` | Python | Coordinates Claude Code and Codex CLI teams through spec-driven waves, parallel lanes, independent-family review, and artifact-bound human approvals. | `awesome-agent-orchestrators.md` (10 stars) |
| **Scalekit** | `scalekit-inc/scalekit-sdk-python` | `MIT` | Python | Integration layer that gives agents per-user OAuth and scoped tool access to 600+ connectors and 35,000+ tools, callable from LangChain, OpenAI Agents... | `awesome-agent-orchestrators.md` (77 stars) |
| **Cowork** | `slashman413/cowork` | `MIT` | TypeScript | Self-hosted Streamable HTTP MCP control plane and plain-file task inbox with ordered rate-limit fallback chains, Project Sessions, and remote worker... | `awesome-agent-orchestrators.md` (12 stars) |

---

## Release Notes and Feature Evolution

* **Verified umbrella snapshot (`2026-12-20`):** Covers `25` repositories spanning TypeScript, Python, Ruby, and Jupyter stacks (`haystack` `27,282` stars, `rocketride-server` `19,832`, `openevolve` `8,067`, `gepa` `7,903`, `open-multi-agent` `7,117`, `rllm` `5,958`, `vibesdk` `5,508`).
* **UI streaming convergence:** Frameworks such as `vercel/ai` and `voltagent` standardized structured tool-call streams and embedded trace hooks for web frontends.
* **Edge hibernation wave:** `cloudflare/agents` and `checkfu` moved stateful WebSocket sessions into hibernating Durable Objects to reduce idle cloud spend.
* **Harness and governance rise:** Projects such as `trueforge`, `cuga-agent`, `open-multi-agent`, and `agentmessaging/protocol` added OAuth MCP, deferred tools, task DAGs, and Ed25519 envelopes.
* **Automated optimization loops:** `openevolve`, `gepa`, and `rllm` brought evolutionary search and RL post-training directly into agent workflows.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| UI stream hooks | `vercel/ai` / `voltagent` | Provider-agnostic streaming tool calls and trace callbacks in TypeScript. | Native Rust `srx-agent` event stream and `srx-otel` `OTLP` spans. |
| Durable hibernation | `cloudflare/agents` | Suspends WebSocket state inside vendor Durable Objects between turns. | Local `SQLite` checkpointing inside `srxd` with zero cloud lock-in. |
| Deferred tool loading | `trueforge` | Defers full MCP tool schemas until needed to curb context bloat. | Built-in progressive tool disclosure inside `srx-agent`. |
| Ed25519 A2A envelopes | `agentmessaging/protocol` | Signs cross-provider agent messages for verifiable delivery. | Signed `SSHSIG` / PQC-ready envelopes inside `srx-relay` and `srx-kernel`. |
| Task DAG approvals | `open-multi-agent` | Coordinator plans DAG tasks with deterministic scheduling and approvals. | Compiled Task DAG IR in `srx-kernel` with `Cedar` policy gates. |
| Optimization evaluator | `openevolve` / `gepa` | Mutates candidate prompts or code via reflective feedback loops. | Isolated `srx-oracle` blind holdout evaluator prevents reward hacking. |

---

## Developer Workflow Analysis

1. **Wire SDK and providers:** The developer installs npm or PyPI packages (`vercel/ai`, `haystack`, `agno`, `trueforge`) and connects provider keys and MCP tools.
2. **Persist session state:** Web and edge apps store turns inside cloud Durable Objects, hosted memory servers, or custom SQL databases.
3. **Trace and optimize:** Teams layer trace callbacks, eval scripts, or offline loops (`openevolve`, `gepa`, `rllm`) outside the local editor and VCS graph.
4. **Consolidate in Sharbh:** Sharbh unifies streaming loops, durable `SQLite` hibernation, `OTLP` tracing, signed envelopes, and `srx-oracle` checks inside one pure-Rust `MIT` daemon.

---

## Empirical Metrics and Benchmarks

* **Harvest adoption highlights:** `haystack` (`27,282` stars), `openevolve` (`8,067` stars), `gepa` (`7,903` stars), `rllm` (`5,958` stars), and `vibesdk` (`5,508` stars) lead community interest.
* **Idle RSS vs. `srx-agent`:** Node.js and Python runtimes carry substantially heavier baseline memory than pure-Rust `srx-agent` (`<40 MB` target; `Unmeasured` head-to-head).
* **Edge hibernation wakeup:** Exact Durable Object cold-resume timings vary by region (`Unmeasured` inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Large non-Rust dependency trees:** npm and PyPI transitive packages widen supply-chain attack surface outside Sharbh's curated `Cargo.lock`.
* **Cloud edge vendor lock-in:** Durable Object state stores (`cloudflare/agents`, `checkfu`) couple deployments to proprietary edge platforms.
* **Unverified evolutionary outputs:** Automated optimization loops (`openevolve`, `gepa`) require isolated blind holdout evaluators (`srx-oracle`) to prevent reward hacking.
* **Missing SPDX metadata:** Several harvest entries omit explicit licenses and cannot enter `MIT` builds directly.

---

## Architectural Trade-offs and Limitations

* **Interpreter runtime tax:** Node, Python, and Ruby runtimes raise idle memory and cold-start latency well above a single native Rust daemon.
* **Cloud platform lock-in:** Durable Objects and hosted edge stacks tie state persistence and scheduling to one vendor control plane.
* **No local ADE surface:** SDKs provide execution loops and HTTP streams without PTY multiplexers, editors, worktrees, or OS sandboxes.
* **Split eval and optimization loops:** Evolutionary optimizers and RL scripts run offline outside verified local change records (`ChangeId`).

---

## SWOT Analysis

* **Strengths:** Broad ecosystem adoption (`haystack` `27,282` stars, `rocketride-server` `19,832`, `openevolve` `8,067`), mature UI streaming primitives, and creative hibernation and optimization patterns.
* **Weaknesses:** Heavy Node.js/Python/Ruby dependency trees, cloud vendor lock-in for Durable Objects, missing local ADE surfaces, and unverified SPDX entries in harvest data.
* **Opportunities:** Distills proven stream, hibernation, deferred-tool, and signed-envelope ideas into a single typed pure-Rust runtime (`srx-agent`).
* **Threats:** npm/PyPI supply-chain attacks widen transitive risk, and unisolated evolutionary loops can reward-hack tests without blind holdout verification.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Unsigned inter-agent HTTP calls allow sender impersonation across workers. | Authenticate IPC with peer credentials and signed envelopes (`Ed25519`/`SSHSIG`). |
| Tampering | Transitive npm/PyPI package compromises mutate execution loops silently. | Keep core runtime in curated pure-Rust `Cargo.lock` with strict license allowlist. |
| Repudiation | Bolted-on observability misses compaction events, retries, or tool denials. | Emit mandatory `OTLP` spans and `srx-audit.db` entries inside the core loop. |
| Information Disclosure | Hosted edge stores and cloud memory servers hold prompts outside user control. | Default to local `SQLite` storage and encrypted `iroh` P2P sync for air-gap privacy. |
| Denial of Service | Unbounded loop frameworks or slow cold starts stall multi-agent workflows. | Apply `srx-kernel` Task DAG budgets, circuit breakers, and local checkpoints. |
| Elevation of Privilege | OAuth connector layers (`600+` tools) widen blast radius when mis-scoped. | Enforce per-tool `Cedar` policies, OS sandboxes, and fail-closed defaults. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Web / Multi-Language SDKs (`25` repos) | Cloud Managed Agent Platforms | Sharbh Pure-Rust Runtime (`srx-agent`) |
| --- | --- | --- | --- |
| License | Mixed `MIT` / `Apache-2.0` / unverified | Proprietary SaaS | Core `MIT` |
| Runtime stack | TypeScript, Python, Ruby, C++ wrappers | Closed cloud containers | Single native Rust daemon |
| Idle RSS / footprint | Heavy Node/Python baseline (`Unmeasured`) | Cloud-only compute | Target `<40 MB` `srx-agent` / `<50 MB` `srxd` |
| Air-gap / offline mode | Often requires hosted edge or cloud APIs | No offline mode | Local-first offline `SQLite` checkpoints |
| ADE integration | Library/API only; no editor or PTY | Web console only | Unified CLI, TUI, GUI, IDE, Web, Mobile |
| Operating cost / TCO | High dep maintenance + cloud edge pricing | Per-task or seat pricing | Zero mandatory cloud worker spend |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack web team:** Needs uniform streaming tool calls and clean UI primitives without juggling incompatible provider payloads.
* **Enterprise harness operator:** Needs OAuth MCP, deferred tool loading, audit logs, and policy controls inside a predictable security boundary.
* **Optimization researcher:** Needs repeatable prompt/code search loops grounded in deterministic blind holdout suites instead of noisy heuristics.
* **Switching friction and migration:** Teams reduce glue-code churn by replacing stacked Node/Python SDKs and edge workers with one typed `srx-agent` runtime speaking `MCP` and `ACP`.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Reward hacking in loops | Evolutionary optimizer reads or games test suite | Unsound patches pass self-checks | Critical | Run `srx-oracle` blind holdouts outside agent write permissions. |
| Edge vendor lock-in | Session state tied to proprietary Durable Objects | High migration cost and outage exposure | High | Persist hibernated sessions in local `SQLite` with standard export paths. |
| Supply-chain compromise | Large npm or PyPI transitive dependency tree | Malicious code runs with host API keys | Critical | Exclude Node/Python from core daemon; audit Rust deps via strict allowlist. |
| Missing license clarity | Harvested repo omits explicit SPDX grant | Blocks clean `MIT` redistribution | Medium | Perform clean-room concept analysis only; never copy unverified source code. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack web teams, enterprise AI platform builders, and optimization researchers assembling multi-provider LLM loops in TypeScript, Python, or Ruby. |
| **Positioning & Messaging** | Positions `25` repos (`vercel/ai` `28,672` stars, `haystack` `27,282` stars, `rocketride-server` `19,832` stars) as composable SDKs for streaming, hibernation, RAG, and prompt search. |
| **Distribution & Acquisition Channels** | Distributes via `npm`, `PyPI`, `RubyGems`, starter kits (`cloudflare/vibesdk`), and GitHub frameworks with optional web consoles (`Vercel AI`, `TrueForge`, `Checkfu`). |
| **Pricing, Packaging & Monetization** | Open-source SDKs (`MIT`, `Apache-2.0`, and several unstated harvest entries) paired with paid edge compute (`Durable Objects`) or hosted memory and OAuth connectors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Lands via quickstart SDK imports (`vercel/ai` streams, `haystack` pipelines, `openevolve`/`gepa` loops), then expands into stateful hibernation, `MCP` connectors, and team control planes. |
| **Ecosystem, Partnerships & Moats** | Built on React/Next.js frontend ecosystems, Cloudflare Durable Objects, LangChain/OpenAI Agents interop, and large Python ML/RAG contributor communities. |
| **Retention, Expansion & Risks** | Risks include wide `npm`/`PyPI` supply-chain trees, Durable Objects vendor lock-in, reward hacking in `openevolve`/`gepa`, missing SPDX grants, and zero local ADE surfaces. |

### Sharbh Counter-GTM Playbook

* Target teams fatigued by stitching `25` fragmented TypeScript/Python SDKs, managing `npm`/`PyPI` CVE churn, Durable Objects lock-in, and bolted-on tracing.
* Consolidate provider streams, deferred `MCP` tools, local `SQLite` hibernation, and `OTLP` spans (`srx-otel`) inside `<40 MB` `srx-agent` and `<50 MB` `srxd` (`ADR-0006`, `ADR-0011`). Add signed envelopes (`srx-relay`), Task DAG IR (`srx-kernel`), and blind `srx-oracle` holdouts (`srx-eval`, `ADR-0007`).
* Replace interpreter bloat and unverified-license scripts with one pure-Rust `MIT` runtime enforcing `Cedar` policies, `AirgapLocal` SQLite + `iroh` state, and verified `Cargo.lock` governance.

---

## How Sharbh Surpasses or Uses This

### What Makes These Frameworks Effective Today

* **Clear stream and tool abstractions:** Vercel AI SDK and TrueForge prove how deferred tool loads and uniform streams simplify UI work.
* **Built-in observability and hibernation:** VoltAgent embeds traces from day one. Cloudflare Agents cuts idle cost with durable hibernation.
* **Structured optimization:** OpenEvolve, GEPA, and rLLM show how automated feedback loops improve prompts and candidate code.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Single native Rust runtime:** `srx-agent` delivers provider-agnostic streams, deferred MCP tools, compaction, and durable state inside one low-RSS binary.
* **Local durable hibernation:** `srxd` checkpoints idle agent sessions to SQLite with instant resume and zero cloud vendor lock-in.
* **Trace-first telemetry:** `srx-otel` records `OTLP` spans, token budgets, and policy decisions inside the core execution loop.
* **Clean-room optimization hooks:** `srx-eval` integrates candidate mutation and `srx-oracle` checks against deterministic local holdout suites.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero Node.js, Python, or Ruby runtime requirements inside the core Sharbh ADE.
* Zero mandatory cloud worker platforms for session hibernation or WebSocket sync.
* Zero bolted-on observability that leaves tool calls or compaction events untraced.
* Zero unverified optimization loops that ship code without blind holdout verification.

---

## Primary Sources

* [vercel/ai](https://github.com/vercel/ai)
* [deepset-ai/haystack (`Apache-2.0`)](https://github.com/deepset-ai/haystack)
* [cloudflare/agents](https://github.com/cloudflare/agents)
* [algorithmicsuperintelligence/openevolve (`Apache-2.0`)](https://github.com/algorithmicsuperintelligence/openevolve)
* [gepa-ai/gepa (`MIT`)](https://github.com/gepa-ai/gepa)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [LangGraph, DeepAgents, and DBOS Dossier](../langgraph-deepagents-dbos/README.md)
* [Microsoft, CrewAI, and Mastra Dossier](../ms-crewai-mastra/README.md)
* [ADK-Rust Dossier](../adk-rust/README.md)
* [Rig Dossier](../rig/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
