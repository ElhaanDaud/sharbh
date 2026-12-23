# mcp-agent

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [lastmile-ai/mcp-agent](https://github.com/lastmile-ai/mcp-agent) (`docs.mcp-agent.com`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** `MCP`-native agent framework (`src/`, `schema/`, `examples/`, `pyproject.toml`, `uv.lock`, optional Temporal durability)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **mcp-agent** (`lastmile-ai/mcp-agent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lastmile-ai/mcp-agent` | SPDX `Apache-2.0` | release `v0.0.21` | stars `8,610` | pushed `2026-01-25` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python SDK framework; no standalone terminal workbench documented in root README. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Library framework consumed by Python applications. |
| **Web** | None | Documentation site at `docs.mcp-agent.com` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Modern Python tooling:** Uses `pyproject.toml`, `uv.lock`, `.python-version`, `Makefile`, and `schema/`.
* **Agent documentation:** Ships root `LLMS.txt`, `gallery.md`, `examples/`, `docs/`, `CONTRIBUTING.md`, and `SECURITY.md`.
* **Optional Temporal durability:** Scales identical agent definitions onto Temporal for pause, resume, and recovery.

---

## Core Concepts and Technical Mechanisms

* **`MCP`-first minimalism:** Built on the thesis that `MCP` plus simple composable patterns outperform sprawling Python meta-frameworks.
* **Application lifecycle wrapper:** `MCPApp` manages startup, config loads, telemetry context, and clean shutdown across attached `MCP` servers.
* **Agent server bindings:** `Agent` instances declare task instructions and attach local functions plus remote `MCP` servers via `server_names`.
* **Declarative YAML configs:** `mcp_agent.config.yaml` defines `MCP` server commands (`uvx`, `npx`), transports, and engine settings, while `mcp_agent.secrets.yaml` isolates API keys.
* **Augmented LLM abstraction:** `AugmentedLLM` wraps provider SDKs across OpenAI, Anthropic, Gemini, Bedrock, and Ollama with uniform tool calls and memory.
* **Dynamic intent routers:** `LLMRouter` and `EmbeddingRouter` route requests to specialized `Agent` instances, tools, or `MCP` servers by semantic intent.
* **Parallel fan-out execution:** `ParallelLLM` runs concurrent worker agents across subtasks and merges their outputs through a fan-in `FanInInput` step.
* **Iterative quality loops:** `EvaluatorOptimizerLLM` pairs a generator agent with an evaluator agent that returns structured feedback until criteria pass.
* **Planner and swarm patterns:** `Orchestrator` and `DeepOrchestrator` decompose complex goals into worker tasks, while `Swarm`, `OpenAISwarm`, and `AnthropicSwarm` handle handoffs.
* **Human approval callbacks:** `HumanInputCallback` pauses workflow steps to ask operators for clarification or permission before sensitive tool calls run.
* **Swappable execution engines:** `AsyncioExecutor` runs local async loops, while `TemporalExecutor`, `SignalRegistry`, and `SignalWaitCallback` enable pause, resume, and crash recovery.

```mermaid
flowchart LR
    App["MCPApp (Python Async)"] --> Ag["Agent + server_names"]
    Ag --> Mcp["Managed MCP Server Lifecycles"]
    Ag --> Pat["Composable Patterns (Router / Parallel / Eval)"]
    Pat --> Dur["Optional Temporal Pause / Resume"]
```

---

## Release Notes and Feature Evolution

* **`v0.0.21` (`2025-05-09`, pushed `2026-01-25`, `8,608` stars, `914` forks, `Apache-2.0`):** Early-stage `v0.0.x` framework that popularized composable `MCP`-native agent patterns and Temporal durability, with slowed release cadence since early 2026.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package layout:** Houses source in `src/`, schemas in `schema/`, examples in `examples/`, logs in `logs/`, and tests in `tests/`.
* **Dependency management:** Locked via `uv.lock` and `pyproject.toml`.

---

## Developer Workflow Analysis

1. **Install SDK:** Engineer installs `mcp-agent` via PyPI (`uv` or `pip`).
2. **Declare `MCPApp` and `Agent`:** Developer names required `MCP` servers (`filesystem`, `fetch`) and attaches an augmented LLM backend.
3. **Compose workflow patterns:** Operator chains simple routing, parallel, or evaluator-optimizer steps over `MCP`.
4. **Enable optional durability:** Team backs long-running jobs with Temporal for crash recovery.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python async runtime plus optional Temporal server).
* **GitHub traction:** `8,608` stars, `914` forks, and `222` open issues on `lastmile-ai/mcp-agent` (`Apache-2.0`), release `v0.0.21`.

---

## Security Posture, CVEs, and User Pain Points

* **Early `v0.0.x` stability and cadence:** Last release tag is `v0.0.21` (`2025-05-09`) with last push `2026-01-25`, lagging `2026-07-28` stateless `MCP` revisions.
* **Un-sandboxed `MCP` server lifecycles:** Spawning local `MCP` servers from Python lacks built-in `Landlock`/`Seatbelt` isolation or per-tool `Cedar` grants.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `222` open issues; Python runtime overhead; external Temporal server complexity for durable pause/resume.

---

## Architectural Trade-offs and Limitations

* **Python + Temporal vs Rust + SQLite:** Sharbh delivers crash-resumable checkpoints natively inside embedded SQLite (`srxd`) with zero external Temporal cluster.
* **Slowing upstream momentum:** Stalled on `v0.0.21` relative to actively maintained `MCP` specs and Rust SDKs (`rmcp`).
* **Missing IDE/ADE layers:** Provides orchestration primitives only, with no editor, CoW worktrees, `SCIP` index, or OS sandbox.

---

## SWOT Analysis

* **Strengths:** Crystal-clear `MCP`-first design (`8,608` stars, `Apache-2.0`), clean composable workflow patterns, and API-compatible durable execution vision.
* **Weaknesses:** Stalled release tag (`v0.0.21`, `2025-05-09`), `222` open issues, Python overhead, and heavy Temporal dependency for durability.
* **Opportunities:** Reinforces Sharbh's own thesis: `MCP` plus simple composable patterns plus durable checkpoints beat sprawling Python meta-frameworks.
* **Threats:** Fast Rust `MCP` clients (`rmcp`) and active 2026 specs supersede early `v0.0.x` Python wrappers rapidly.

---

## Competitive Positioning and TCO

| Dimension | mcp-agent (`v0.0.21`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python async (+ Temporal) | Pure-Rust `srx-agent` + `srxd` |
| Durability engine | External Temporal cluster | Embedded SQLite checkpoints |
| `MCP` spec posture | Early `2025` (`v0.0.21`) | `2026-07-28` stateless `MCP` (`rmcp`) |
| Tool gating | Server-level allowlist | Per-session `Cedar` grants (`CMD_MCP_CALL`) |
| Default sandbox | None | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Implementing `MCP`-first composable patterns and SQLite durability inside pure-Rust `srxd` removes both Python overhead and Temporal cluster operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agent engineer:** Wants simple composable workflow patterns built directly atop `MCP` without bloated framework abstractions.
* **Reliability operator:** Wants pause, resume, and crash-recovery checkpoints without deploying a separate distributed Temporal cluster.
* **Security team:** Needs OS sandboxing and per-tool `Cedar` grants around every managed `MCP` server lifecycle.
* **Switching costs:** Low; `MCP` server configs and composable pattern definitions map cleanly into `srx-agent` workflows.

---

## STRIDE Threat Model

| Category | Risk in mcp-agent (`v0.0.21`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale `MCP` client misses newer auth metadata | Target current `RFC 8707`/`RFC 9728` specs |
| **Tampering** | Managed stdio server alters workspace freely | CoW worktrees and scoped write allowlists |
| **Repudiation** | Workflow retries obscure original step sequence | Append-only `srx-audit.db` step receipts |
| **Information Disclosure** | Server env exposes plaintext provider secrets | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded evaluator-optimizer loops stall | Hard step and budget circuit breakers |
| **Elevation of Privilege** | Broad `filesystem` server rights on host | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Stale `v0.0.21` misses `MCP` spec updates | Handshake failures with new servers | Medium | Conformance test | Track active `rmcp` / stateless `MCP` |
| External Temporal cluster unavailable | Durable workflows stall | Medium | Health check | Embed SQLite durability directly in `srxd` |
| Managed stdio server crashes mid-run | Lost state without checkpoint | Low | Heartbeat probe | Persist step checkpoints before each call |
| Over-broad `filesystem` MCP scope | Unintended file exposure | High | `Cedar` policy check | Scope mounts strictly to CoW worktree |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python AI engineers and platform teams who build multi-server `MCP` agent workflows without heavyweight graph meta-frameworks. |
| **Positioning & Messaging** | Minimal `MCP`-first agent framework that implements Anthropic composable patterns (`Router`, `Parallel`, `Eval`) with optional Temporal pause and resume. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`lastmile-ai/mcp-agent`, `8,610` stars, `914` forks), PyPI (`uv` or `pip`), `docs.mcp-agent.com`, `LLMS.txt`, and `gallery.md`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` Python SDK (`v0.0.21`). Commercial revenue and Temporal Cloud hosting spend remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption: install via `uv`, wire `MCPApp` with `server_names`, chain patterns, and add Temporal durability later. |
| **Ecosystem, Partnerships & Moats** | Early mindshare in Anthropic workflow patterns, Temporal durable-execution tie-in, and ready-made `examples/` templates. |
| **Retention, Expansion & Risks** | Retention faces risk from stalled `v0.0.21` releases (`2025-05-09`, last push `2026-01-25`), `222` open issues, and un-sandboxed stdio lifecycles. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Python `mcp-agent` teams blocked by Temporal cluster operations, `v0.0.21` spec drift against `2026-07-28` stateless `MCP`, or un-sandboxed `filesystem` servers.
* **Migration and proof-of-value:** Port `MCPApp` `server_names` configs into `srx-agent` over pure-Rust `rmcp` with embedded SQLite checkpoints in `srxd`. Enforce `Cedar` grants (`CMD_MCP_CALL`), `Landlock`/`Seatbelt` isolation (`ADR-0007`), and `Refinery` merge gates (`ADR-0005`).
* **Counter-messaging:** Keep composable `MCP`-first simplicity without Python async bloat, Temporal server ops, or bare host filesystem exposure under a clean-room `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes mcp-agent Effective Today

* Validated a timeless design principle (`8,608` stars, `Apache-2.0`): `MCP` plus simple, composable patterns and durable pause/resume beats sprawling agent frameworks.

### How Sharbh Outperforms or Uses It

* **Zero-Temporal pure-Rust durability:** Delivers crash-resumable checkpoints in embedded SQLite inside `srxd` with minimal idle RSS.
* **Current `MCP` + `Cedar` security:** Targets active `MCP` specs via pure-Rust `rmcp` with per-session `Cedar` grants and `Landlock`/`Seatbelt` isolation (`ADR-0007`).
* **Full multi-surface ADE:** Pairs composable patterns with CoW worktrees, `SCIP`/`LSP` indexing, and the `Refinery` merge queue (`ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python async runtime overhead and stalled `v0.0.21` upstream cadence.
* Requiring an external Temporal cluster just to pause and resume agent runs.
* Un-sandboxed `MCP` stdio lifecycles with broad host filesystem access.

---

## Primary Sources

* [lastmile-ai/mcp-agent Repository (Apache-2.0)](https://github.com/lastmile-ai/mcp-agent)
* [lastmile-ai/mcp-agent Releases (v0.0.21)](https://github.com/lastmile-ai/mcp-agent/releases)
* [lastmile-ai/mcp-agent README](https://github.com/lastmile-ai/mcp-agent/blob/main/README.md)
* [mcp-agent Documentation](https://docs.mcp-agent.com)

---

## Cross-References

* [Temporal Dossier](../temporal/README.md)
* [MCP Protocol Dossier](../mcp/README.md)
* [any-agent Dossier](../any-agent/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
