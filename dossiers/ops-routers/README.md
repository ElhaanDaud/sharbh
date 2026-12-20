# Operations Monitors, Model Routers, and MCP Control Planes

* **Category:** Section 9. Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Access & License:** Mixed `Apache-2.0` and unverified entries in harvest metadata
* **Language / Stack:** Go, Python, TypeScript, and shell-based proxies, tmux coordinators, and usage monitors
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [cyclops-team/cyclops](https://github.com/cyclops-team/cyclops) | [maciek-roboblog/claude-code-usage-monitor](https://github.com/maciek-roboblog/claude-code-usage-monitor) | [weave-os/router](https://github.com/weave-os/router) | [harnessrouter/harnessrouter](https://github.com/harnessrouter/harnessrouter)
* **Scope:** 11 repositories for agent mailboxes, quota dashboards, model routers, and MCP gateways
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `11` repositories (`Apache-2.0` + unverified harvest entries) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ccusage`, routers, and gateways expose local CLI commands or proxy flags. |
| **TUI** | Partial | Usage Monitor ships a live terminal dashboard. Cyclops targets tmux panes. |
| **Desktop GUI** | Partial | Cyclops includes an optional workspace UI for team oversight. |
| **IDE** | None | None of these tools embeds a code editor, AST index, or diff workspace. |
| **Web** | Partial | Self-hosted gateways expose HTTP admin APIs or status views. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transcript-scraped burn tracking:** Usage monitors parse local JSONL session logs to estimate token spend, window pressure, and rolling 5-hour/weekly quota limits.
* **Multi-provider HTTP proxies:** Routers such as `weave-os/router` and `harnessrouter` intercept OpenAI/Anthropic wire calls to route tasks across cheaper or faster models.
* **Inter-agent mailboxes:** Lightweight coordination proxies pass structured prompts and status updates across separate `tmux` panes without native ACP event streams.
* **Policy-gating hooks:** Experimental MCP gateways sit in front of local tool servers to enforce allowlists and audit logs outside the agent runtime.

---

## Core Concepts and Technical Mechanisms

This group collects 11 operational tools that route model requests, monitor subscription burn rates, mediate agent mailboxes, and enforce MCP policies.

```mermaid
flowchart LR
    Agents["CLI Agents / tmux Panes"] --> Router["HTTP Model Router Proxy"]
    Agents --> Mail["Agent Mailbox / Coordinator"]
    Agents --> Mon["JSONL Usage / Quota Monitor"]
    Router --> Providers["Upstream Cloud / Local LLMs"]
    Mail --> Agents
    Mon --> Dash["Cost & Rate-Limit Dashboard"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cyclops** | `cyclops-team/cyclops` | Unverified (not in harvest) | tmux, CLI, UI | Coordinates tmux agents via a durable FIFO mailbox with human-composer guardrails. | `awesome-agent-orchestrators.md` |
| **Claude Code Usage Monitor** | `maciek-roboblog/claude-code-usage-monitor` | Unverified (not in harvest) | CLI, TUI | Tracks live token burn rate and forecasts cap exhaustion in a terminal view. | `awesome-ade.md` |
| **Weave Router** | `weave-os/router` | `Apache-2.0` | Go | Proxies Anthropic, OpenAI, and Gemini APIs and picks models via a local embedder. | `awesome-cli-coding-agents.md`, `topic-agentic-coding.json` (6,523 stars) |
| **HarnessRouter** | `harnessrouter/harnessrouter` | `Apache-2.0` | Python | Exposes Codex, Claude Code, Hermes, PI, and DSH behind one session and stream API. | `topic-coding-agent.json` (4,708 stars) |
| **Claudexor** | `razzant/claudexor` | Unverified (not in harvest) | CLI | Rotates one coding thread across harnesses, quota profiles, Best-of-N runs, and reviews. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `awesome-opencode.md` |
| **claude-code-router** | `musistudio/claude-code-router` | Unverified (not in harvest) | TypeScript | Routes Claude Code requests to arbitrary backends with per-task rules and cost caps. | `awesome-ade.md`, `awesome-cli-coding-agents.md` |
| **Gram** | `speakeasy-api/gram` | Unverified (not in harvest) | Gateway | Runs an MCP control plane with identity-based tool access, action policies, and logs. | `awesome-agent-orchestrators.md` |
| **Unified AI System** | `happy520ai/unified-ai-system` | Unverified (not in harvest) | Gateway | Adds virtual-key budgets, response cache, and hash-chained logs in front of LLM APIs. | `awesome-agent-orchestrators.md` |
| **ccusage** | `ccusage/ccusage` | Unverified (not in harvest) | TypeScript, CLI | Parses local session logs into daily, monthly, and per-session cost reports. | `awesome-ade.md`, `awesome-claude-code.md` |
| **Cognipeer Agent SDK** | `Cognipeer/agent-sdk` | `MIT` | TypeScript | TypeScript agent runtime with planning, sub-agents, human-in-the-loop approvals, MCP tools, and OpenTelemetry tracing. OpenAI, Anthropic, Azure... | `awesome-agent-orchestrators.md` (7 stars) |
| **aGiTrack** | `core-aix/agitrack` | `Apache-2.0` | Python | Takes what a coding agent produces and commits each turn to git, recording the prompt, model, and that turn's token cost in the commit message, with... | `awesome-agent-orchestrators.md` (25 stars) |

---

## Empirical Metrics and Benchmarks

* **Quota prediction accuracy:** Transcript-scraping monitors approximate vendor rolling rate limits but drift whenever providers alter hidden billing weights (`Unmeasured`).
* **Proxy hop latency:** Extra Go/Python/TS reverse-proxy hops add request overhead versus in-process Rust `srx-llm` routing (`Unmeasured`).
* **Cache-hit impact:** Stateless routers that switch providers mid-session forfeit `80-90%` prompt KV-cache discounts unless sticky pinning is enabled.

---

## Security Posture, CVEs, and User Pain Points

* **Unencrypted API keys in sidecar configs:** Standalone routers commonly store provider keys in plaintext `.env` or JSON files readable across same-UID processes.
* **Unauthenticated localhost ports:** Local proxy dashboards and mailboxes risk SSRF or cross-pane prompt injection when bound without token auth.
* **Unverified license metadata:** Several entries in harvest data omit explicit SPDX headers, blocking direct reuse inside Sharbh's `MIT` workspace.
* **Brittle JSONL schema coupling:** Provider transcript format updates break external burn-rate scrapers silently.

---

## Architectural Trade-offs and Limitations

* **Separate proxy hops:** External routers and gateways add extra processes, ports, TLS setup, and failure modes outside the host daemon.
* **Vendor CLI fragility:** Wrappers around external CLIs with tmux mailboxes or profile rotation break when vendors rename flags or change auth rules.
* **Split telemetry silos:** Usage dashboards read post-hoc JSONL logs rather than live token, latency, and policy events inside the execution loop.
* **Partial policy enforcement:** Stand-alone gateways inspect API payloads without OS sandbox visibility into local file writes or shell commands.

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **Fail-closed mailbox guards:** Cyclops prevents automated notifications from damage to an active human prompt buffer.
* **Cost-aware model routing:** Weave Router and `claude-code-router` match request difficulty to cheaper or local models.
* **Governed MCP and burn alerts:** Gram enforces per-action identity policy. Usage Monitor and `ccusage` give early quota warnings.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Native router inside `srx-route`:** Sharbh embeds Anthropic, OpenAI, Gemini, and local model routing directly inside `srxd` with zero extra proxy hop.
* **Live budget ledger:** `srx-ledger` tracks virtual-key budgets, burn-rate forecasts, and hash-chained audit events in real time for every turn.
* **Cedar-backed MCP gate:** `srx-policy` enforces identity and per-action rules uniformly across MCP tools, shell calls, and file edits.
* **Guarded native mailbox:** `srx-ipc` delivers typed FIFO agent messages without tmux keystroke injection or composer races.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero multi-process proxy sprawl with mismatched JSONL parsers and separate admin servers.
* Zero brittle tmux screen scrapes to coordinate agents across panes.
* Zero credential or quota-rotation hacks that violate provider session boundaries.
* Zero unverified gateway code inside the Sharbh trust boundary.

---

## Primary Sources

* [cyclops-team/cyclops](https://github.com/cyclops-team/cyclops)
* [maciek-roboblog/claude-code-usage-monitor](https://github.com/maciek-roboblog/claude-code-usage-monitor)
* [weave-os/router](https://github.com/weave-os/router)
* [harnessrouter/harnessrouter](https://github.com/harnessrouter/harnessrouter)
* [razzant/claudexor](https://github.com/razzant/claudexor)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [LiteLLM Dossier](../litellm/README.md)
* [OpenRouter Dossier](../openrouter/README.md)
* [Portkey Gateway Dossier](../portkey-gateway/README.md)
* [AgentGateway Dossier](../agentgateway/README.md)
* [Bifrost Dossier](../bifrost/README.md)
* [Cedar Policy Dossier](../cedar-policy/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
