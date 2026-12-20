# Web and Multi-Language Agent SDKs

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory, QA, SRE, Eval, and AI Languages (Track 8B)
* **Access & License:** Permissive `MIT` and `Apache-2.0` (several entries omit a license field in harvest data)
* **Language / Stack:** TypeScript, Python, Ruby, and Jupyter Notebooks across cloud edge workers, pipeline engines, and evolutionary optimizers
* **Sharbh Verdict:** **Supersede**
* **Scope:** 12 repositories for web agent SDKs, enterprise harnesses, and optimization frameworks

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

---

## Core Concepts and Technical Mechanisms

This group tracks twelve non-Rust agent SDKs, edge runtimes, enterprise harnesses, and optimization loops. Sharbh studies their abstractions and supersedes them with a single typed Rust runtime.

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

---

## Architectural Trade-offs and Limitations

* **Interpreter runtime tax:** Node, Python, and Ruby runtimes raise idle memory and cold-start latency well above a single native Rust daemon.
* **Cloud platform lock-in:** Durable Objects and hosted edge stacks tie state persistence and scheduling to one vendor control plane.
* **No local ADE surface:** SDKs provide execution loops and HTTP streams without PTY multiplexers, editors, worktrees, or OS sandboxes.
* **Split eval and optimization loops:** Evolutionary optimizers and RL scripts run offline outside verified local change records (`ChangeId`).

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8)
* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [LangGraph, DeepAgents, and DBOS Dossier](../langgraph-deepagents-dbos/README.md)
* [Microsoft, CrewAI, and Mastra Dossier](../ms-crewai-mastra/README.md)
* [ADK-Rust Dossier](../adk-rust/README.md)
* [Rig Dossier](../rig/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
