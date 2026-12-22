# Operations Monitors, Model Routers, and MCP Control Planes

* **Category:** Section 9. Observability, Tracing, Evals, and MCP/LLM Gateways (Domain A)
* **Access & License:** Mixed `Apache-2.0` and unverified entries in harvest metadata
* **Language / Stack:** Go, Python, TypeScript, and shell-based proxies, tmux coordinators, and usage monitors
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [cyclops-team/cyclops](https://github.com/cyclops-team/cyclops) | [maciek-roboblog/claude-code-usage-monitor](https://github.com/maciek-roboblog/claude-code-usage-monitor) | [weave-os/router](https://github.com/weave-os/router) | [harnessrouter/harnessrouter](https://github.com/harnessrouter/harnessrouter)
* **Scope:** 11 repositories for agent mailboxes, quota dashboards, model routers, and MCP gateways
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cyclops-team/cyclops` | SPDX `MIT` | release `v1.1.0` | stars `14` | pushed `2026-09-08` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **JSONL burn-rate monitors (`ccusage`, Usage Monitor)** | Parsed local transcripts into daily/monthly spend and cap exhaustion forecasts. | Gave early visibility into rolling vendor quotas. |
| **Semantic & multi-harness routers (`Weave Router`, `HarnessRouter`)** | Proxied multi-provider APIs (`6,523` / `4,708` stars, `Apache-2.0`) behind unified endpoints. | Validated cost-aware model selection across harnesses. |
| **Governed gateways & mailboxes (`Gram`, `Cyclops`, `aGiTrack`)** | Added virtual-key budgets, FIFO composer guards, and per-turn Git cost logs. | Highlighted need for unified in-daemon routing, IPC, and ledgers. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| Local `.env` / JSON proxy keys | Sidecar config | Plaintext provider credentials common in standalone routers. |
| Localhost proxy / admin port | Network bind | Exposes routing or dashboard HTTP APIs (needs auth + TLS). |
| JSONL transcript paths | User-local | Read by `ccusage` / Usage Monitor; brittle across CLI updates. |
| Virtual-key budgets / rules | Gateway config | Enforces per-task cost caps and tool allowlists (`Unified AI System`, `Gram`). |

---

## Developer Workflow Analysis

1. **Launch sidecar router:** Operator starts `Weave Router`, `HarnessRouter`, or `claude-code-router` on localhost.
2. **Attach agents or `tmux`:** CLIs point API base URLs to the local proxy; `Cyclops` routes messages via FIFO mailboxes.
3. **Monitor burn rate:** Developer watches `ccusage` or Usage Monitor TUIs for cap exhaustion warnings.
4. **Enforce tool rules:** Optional MCP gateway (`Gram`) checks allowlists outside the OS sandbox.
5. **Audit per-turn cost:** `aGiTrack` or gateway logs record prompt, model, and token spend post-hoc.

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

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Strong router adoption (`Weave Router` `6,523` stars, `HarnessRouter` `4,708` stars); FIFO composer guards (`Cyclops`); quota forecasts (`ccusage`); per-turn Git cost logs (`aGiTrack`). |
| **Weaknesses** | Extra proxy hops/ports/TLS; plaintext sidecar keys; brittle JSONL transcript scraping; stateless routers bust `80-90%` KV-cache discounts; unverified licenses. |
| **Opportunities** | Embedding routing, live token ledgers, FIFO IPC, and `Cedar` gates inside `srxd` removes every sidecar hop and scrape hack. |
| **Threats** | In-process pure-Rust `srx-route` + `srx-ledger` + `srx-ipc` beats multi-process Go/Python/TS proxies on latency, security, and cache hits. |

### Strategic Takeaways

* Integrate routing (`srx-route`), live turn ledgers (`srx-ledger`), `Cedar` MCP gates (`srx-policy`), and typed FIFO IPC (`srx-ipc`) directly inside `srxd`.
* Default to sticky prefix pinning so cost-aware routing never throws away `80-90%` prompt KV-cache discounts.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Ops/router cluster (`11` repos)** | `Apache-2.0`, `MIT`, unverified entries | Multiple Go/Python/TS proxy processes (`Unmeasured` RSS) | High sidecar ops, TLS & cache-miss token cost |
| **Hosted LLM gateways** | Mixed OSS/SaaS | External cloud relay hops | Privacy egress risk & recurring SaaS fees |
| **Sharbh (`srx-route` + `srx-ledger`)** | Pure-Rust **`MIT`** in-daemon stack | Zero extra proxy hop inside `<50 MB` `srxd`; full `Airgap-Local` | Zero license cost; sticky cache pinning cuts spend |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Cost-conscious team lead** | Forecast quota exhaustion and route simple turns to cheaper/local models. | Low switching cost: use `srx-route` intent ladders + `srx-ledger` live budgets. |
| **Swarm operator** | Send inter-agent messages without corrupting an active human composer. | Immediate upgrade from `tmux` FIFO hacks to typed `srx-ipc` mailboxes. |
| **Security engineer** | Remove plaintext sidecar `.env` keys and unauthenticated localhost ports. | High pull off sidecar proxies to OS-keyring + `SO_PEERCRED` sockets. |

---

## STRIDE Threat Model

| Threat | Mechanism in Ops/Router Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated localhost proxy/mailbox ports allow local SSRF. | Use `SO_PEERCRED`-verified Unix domain sockets inside `srxd`. |
| **Tampering** | `tmux` keystroke injection corrupts active prompts or commands. | Use typed FIFO IPC inside `srx-ipc` with zero screen scraping. |
| **Repudiation** | Post-hoc JSONL logs miss dropped or failed turn events. | Write hash-chained real-time audit records into `srx-ledger`. |
| **Information Disclosure** | Plaintext `.env`/JSON sidecar configs leak provider API keys. | Seal keys in OS keyring; inject solely in host egress proxy. |
| **Denial of Service** | Extra proxy hops add failure modes and stall multi-agent bursts. | Route in-process via `srx-route` with 5 SQLite circuit breakers. |
| **Elevation of Privilege** | Gateways inspect API JSON while missing local FS/shell calls. | Enforce unified `Cedar` rules across MCP, shell, and file edits. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Provider JSONL change breaks burn monitor** | Medium | High | Parser error | Meter tokens live inside `srx-ledger` in-turn hooks. |
| **Stateless router busts KV-cache prefix** | Medium | High | Cache-hit drop | Pin sessions by prefix hash inside `srx-route`. |
| **Plaintext proxy `.env` leaked to child** | Critical | Medium | Secret scanner | Keep all provider keys inside OS keyring + egress proxy. |
| **Localhost admin port hit via SSRF** | High | Medium | Socket audit | Bind IPC strictly to per-user `SO_PEERCRED` Unix sockets. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cost-conscious CLI coding operators and multi-agent power users who track vendor burn rates, rotate profiles, and route prompts across LLMs. |
| **Positioning & Messaging** | Cluster of `11` repositories (`Weave Router`, `HarnessRouter`, `Cyclops`, `ccusage`, `Gram`, and more) positioned as lightweight sidecars for routing, burn alerts, and MCP gates. |
| **Distribution & Acquisition Channels** | Distributes across GitHub and curated awesome lists (`awesome-ade`, `awesome-agent-orchestrators`), led by `weave-os/router` (`6,523` stars) and `harnessrouter` (`4,708` stars). |
| **Pricing, Packaging & Monetization** | Free OSS proxies and CLI monitors (`Apache-2.0`, `MIT`, and unverified harvest entries); hosted gateway tiers (`Gram` and `Unified AI System`) stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Grassroots sidecar adoption: point CLI base URLs at a localhost proxy, attach `ccusage` over JSONL logs, or wrap `tmux` panes with `Cyclops`. |
| **Ecosystem, Partnerships & Moats** | Integrates with `Claude Code`, `Codex`, `Hermes`, `OpenAI`, `Anthropic`, and `Gemini`, plus git-cost trailers (`aGiTrack`) and virtual-key budgets. |
| **Retention, Expansion & Risks** | Immediate quota visibility drives daily use, while proxy hops busting `80-90%` KV-cache hits, brittle JSONL scrapers, plaintext `.env` keys, and unverified licenses create churn. |

### Sharbh Counter-GTM Playbook

* Target operators fatigued by multi-process Go/Python/TS proxy sprawl, broken JSONL quota scrapers, plaintext `.env` keys, and KV-cache misses across `11` sidecar repos.
* Consolidate routing (`srx-route`), real-time turn ledgers (`srx-ledger`), `Cedar` MCP policy (`srx-policy`), and typed FIFO mailboxes (`srx-ipc`) inside `<50 MB` `srxd` (`ADR-0001`–`ADR-0008`, `FF-LLM-001`).
* Counter sidecar proxies with zero extra HTTP hops, sticky prefix pinning that keeps `80-90%` KV-cache discounts, `SO_PEERCRED` sockets, and `MIT` clean-room licensing.

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **Fail-closed mailbox guards:** Cyclops prevents automated notifications from damage to an active human prompt buffer.
* **Cost-aware model routing:** Weave Router and `claude-code-router` match request difficulty to cheaper or local models.
* **Governed MCP and burn alerts:** Gram enforces per-action identity policy. Usage Monitor and `ccusage` give early quota warnings.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Native router inside `srx-route`:** Sharbh embeds Anthropic, OpenAI, Gemini, and local model routing directly inside `srxd` with zero extra proxy hop (`ADR-0001`, `ADR-0005`, `FF-LLM-001`).
* **Live budget ledger:** `srx-ledger` tracks virtual-key budgets, burn-rate forecasts, and hash-chained audit events in real time for every turn (`ADR-0003`, `ADR-0008`).
* **Cedar-backed MCP gate:** `srx-policy` enforces identity and per-action rules uniformly across MCP tools, shell calls, and file edits (`ADR-0004`, `ADR-0007`).
* **Guarded native mailbox:** `srx-ipc` delivers typed FIFO agent messages without tmux keystroke injection or composer races (`ADR-0002`, `ADR-0006`).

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
