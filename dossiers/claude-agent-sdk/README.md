# Anthropic Claude Agent SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anthropics/claude-agent-sdk-python](https://github.com/anthropics/claude-agent-sdk-python)
* **Access & License:** **Mixed / Proprietary core** — Python wrapper repo `anthropics/claude-agent-sdk-python` is **MIT**, while the bundled **Claude Code CLI binary** and runtime execution fall under **Anthropic Commercial Terms (Proprietary)**
* **Language / Stack:** **Python** (and companion TypeScript SDK) spawning a bundled closed-source Claude Code subprocess
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Agent SDK** (`anthropics/claude-agent-sdk-python`, `anthropics/claude-agent-sdk-typescript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-agent-sdk-python` | SPDX `MIT` | release `v0.2.200` | stars `8,833` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Spawns the bundled proprietary `claude` CLI binary behind `-p` JSON streams. |
| **TUI** | None | Headless SDK library; interactive TUI lives inside the separate Claude Code CLI. |
| **Desktop GUI** | None | No desktop app inside the SDK repo. |
| **IDE** | None | No direct editor extension inside this package. |
| **Web** | None | Server-side SDK only; no web workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auth & cloud environment variables:** Reads `ANTHROPIC_API_KEY` plus cloud-provider credentials for Amazon Bedrock, Google Vertex AI, and Microsoft Foundry / Azure AI.
* **Subprocess controls:** `ClaudeAgentOptions.env` merges custom timeout, stall-detection, and proxy variables into the child CLI process; `cli_path` swaps the executable.
* **Community wrappers:** Third-party language bindings (Elixir, Go, Rust) drive `claude -p --output-format json` over `stdin`/`stdout` pipes.

---

## Core Concepts & Technical Mechanisms

The Claude Agent SDK wraps the proprietary Claude Code CLI inside async Python and TypeScript APIs so callers reuse Anthropic's editing loop, compaction, and built-in tools without implementing a harness from scratch.

* **Subprocess bridge architecture:** Spawns the bundled `Claude Code` CLI binary and parses structured `JSON`-line message streams instead of calling the `Messages API` tool loop directly.
* **Async entrypoints:** Provides one-shot `query()` and stateful `ClaudeSDKClient` primitives yielding typed `AsyncIterator` message streams.
* **Bundled CLI binary:** Ships the closed-source `Claude Code` executable inside the wheel distribution, with `cli_path` permitting custom overrides.
* **Built-in coding toolset:** Delegates `Read`, `Write`, `Edit`, and `Bash` execution plus context compaction to the child CLI process.
* **In-process custom `MCP` tools:** Lets `Python` applications expose native functions to Claude as in-process `MCP` servers without spawning separate sidecar processes.
* **Tool permission controls:** Exposes `allowed_tools`, `disallowed_tools`, and `permission_mode` (for example `'acceptEdits'`) on `ClaudeAgentOptions`.
* **Reasoning & budget knobs:** Configures `system_prompt`, `max_turns`, `thinking`, and `effort` limits per run inside `ClaudeAgentOptions`.
* **Project skill discovery:** Controls which project-local skill directories load into the agent context via the `skills` option.
* **Session transcript mirroring:** Persists and flushes session state externally through `session_store` and `session_store_flush`.
* **Subprocess environment merging:** Injects custom key-value pairs into the spawned CLI through the `env` dictionary on `ClaudeAgentOptions`.
* **Non-Python headless contract:** Documents direct subprocess usage via `claude -p --output-format json` for languages outside `Python` and `TypeScript`.

```mermaid
flowchart LR
    PyApp["Python App (query / ClaudeSDKClient)"] --> Opts["ClaudeAgentOptions (tools, skills, env)"]
    Opts --> Bridge["JSON-Lines Subprocess Bridge"]
    Bridge --> Bin["Bundled Claude Code CLI (Proprietary)"]
    Bin --> InProc["In-Process Python MCP Tools"]
    Bin --> LocalTools["Built-in Read / Write / Edit / Bash"]
    Bin --> API["Anthropic / Bedrock / Vertex / Foundry"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.200` (pushed `2026-12-18`, `8,828` stars):** Active `MIT` wrapper shipping `ClaudeSDKClient`, `ClaudeAgentOptions`, in-process `MCP` hooks, `skills`, and `session_store_flush`.
* **Cloud auth expansion:** Supports direct `ANTHROPIC_API_KEY` alongside `Bedrock`, `Vertex AI`, and `Microsoft Foundry` / `Azure AI`.
* **Licensing boundary (verified `2026-12-20`):** Wrapper carries `MIT` SPDX, yet the bundled executing CLI binary falls under **Anthropic Commercial Terms (Proprietary)**.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Option | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ClaudeAgentOptions.cli_path` | Subprocess | Overrides bundled `claude` CLI binary | Native pure-Rust `srx-agent` |
| `allowed_tools` / `permission_mode` | Policy | Tool allow/deny + `'acceptEdits'` | Fail-closed `Cedar` (`srx-policy`) |
| `max_turns` / `thinking` / `effort` | Budget | Per-run turn and reasoning limits | `5` SQLite circuit breakers in `srxd` |
| `skills` | Context | Project-local skill directory discovery | Native `SKILL.md` loader |
| `session_store` / `env` | State | External transcript flush + child env | `srx-audit.db` + `srx-sandbox` |

---

## Developer Workflow Analysis

1. **Install SDK wheel:** Python or TypeScript developer installs the `MIT` wrapper package containing the bundled proprietary `Claude Code` binary.
2. **Configure options:** App defines `ClaudeAgentOptions` (`allowed_tools`, `permission_mode`, `max_turns`, `skills`, in-process `MCP`).
3. **Spawn child CLI:** `query()` or `ClaudeSDKClient` launches the subprocess and consumes structured `JSON`-line streams.
4. **Sharbh approach:** Implements compaction, permissions, hooks, and `rmcp` tools natively in `MIT` Rust (`srx-agent`) with multi-provider `srx-llm`, reserving user-installed `claude` strictly for optional `ACP` escape hatches.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** Anthropic publishes no standalone SDK cold-start latency or idle-RSS benchmarks (`Unmeasured` subprocess memory footprint per session).
* **Repository baseline:** `v0.2.200` carries `8,828` GitHub stars with active commits pushed `2026-12-18`.
* **Runtime overhead:** Every active agent session requires a separate host `Python` runtime plus a bundled `Claude Code` child process.

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary binary behind an `MIT` wrapper:** The `MIT` label on `claude-agent-sdk-python` obscures that the executing harness is proprietary and closed-source.
* **Single-vendor lock-in (pain point):** Prevents routing subagents across open local models, `OpenAI`, `Gemini`, or offline air-gapped endpoints inside the core loop.
* **Opaque prompt & compaction drift (pain point):** Changes to bundled CLI versions alter system prompts, compaction behavior, and tool schemas without transparent source diffs.
* **Process sprawl & cost:** Spawning one full CLI subprocess per concurrent agent session inflates RAM and complicates deterministic cancellation or OS sandboxing.
* **Commercial Terms restrictions:** Bundling or redistributing the proprietary CLI binary conflicts with Sharbh's `MIT` license boundary.
* **CVEs and advisories:** Proprietary bundled CLI internals limit independent external audit (`Unmeasured` public CVE history).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean headless SDK API (`query()`, `ClaudeSDKClient`, `permission_mode`, in-process `MCP`); broad cloud auth (`Bedrock`, `Vertex`, `Foundry`); `8,828` stars. |
| **Weaknesses** | Closed proprietary CLI bundled under `MIT` wrapper; single-vendor Anthropic lock-in; per-session subprocess RAM tax; opaque compaction drift. |
| **Opportunities** | Delivering matching headless ergonomic hooks, compaction, and in-process `rmcp` tools in pure-Rust `srx-agent` with multi-provider `srx-llm`. |
| **Threats** | Commercial Terms violations from bundling proprietary binaries and vendor prompt/schema regressions on CLI auto-updates. |

### Strategic Takeaways

* **SO:** Implement compaction, `Cedar` permission modes, hooks, and in-process `rmcp` tools natively in `MIT` Rust (`FF-AGT-003`).
* **WO:** Multiplex concurrent agents as async Rust tasks inside one `<50 MB` `srxd` daemon instead of spawning per-session CLI subprocesses.
* **ST:** Exclude `claude-agent-sdk-python` and bundled proprietary binaries strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Allow user-owned `claude` CLIs strictly as optional out-of-process `ACP` escape hatches without bundling them.

---

## Competitive Positioning and TCO

| Dimension | `Claude Agent SDK` | `BYO` `ACP` Escape Hatch | `Sharbh` (`srx-agent`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` wrapper + **Proprietary** bin | User subscription | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `Python` + child CLI per session | User-installed CLI | `<50 MB` single `srxd` | Async tasks |
| **Offline / Air-Gap** | `0%` Anthropic/cloud only | Vendor-dependent | Full `AirgapLocal` default | Local-first |
| **Model Choice** | Anthropic / Bedrock / Vertex | Vendor-specific | Multi-provider `srx-llm` | BYOK + local |
| **Sharbh Status** | **Disqualified** | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent App Builder** | Embed a coding loop with permissions. | Bundled closed binary + vendor lock. | Medium rewriting SDK callbacks. | Pure-Rust `srx-agent` + `rmcp`. |
| **Compliance Officer** | Verify shipped binaries are `MIT`. | `MIT` wrapper hides closed CLI. | Zero; excluded from Cargo graph. | Audited pure-`MIT` Rust crates. |
| **Air-Gapped Team** | Run multi-provider/local agents. | Locked to Anthropic cloud tiers. | High staying on proprietary CLI. | `srx-llm` + `AirgapLocal` default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered `cli_path` swaps malicious binary. | Manual path setting. | Signed binary verification + native core. |
| **Tampering** | Bundled CLI update silently changes prompts. | Version pinning in wheel. | Open source-controlled prompts in `srx`. |
| **Repudiation** | Disputed tool edit across subprocess run. | Optional `session_store`. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | `env` dict leaks host secrets to child CLI. | Manual env scoping. | Host credential-injecting egress proxy. |
| **Denial of Service** | Concurrent CLI subprocesses exhaust RAM. | `max_turns` per run. | Async task pool + Broker caps in `srxd`. |
| **Elevation of Privilege** | `'acceptEdits'` / `Bash` mutates host OS. | Tool allow/deny list. | Fail-closed `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Commercial Terms breach via binary bundle** | Critical | Low | Legal exposure | Cargo/wheel audit | Never bundle closed CLI binaries. |
| **Opaque CLI update breaks tool schema** | High | Medium | Agent pipeline failure | CI regression | Open versioned prompts in `srx-agent`. |
| **Per-session subprocess RAM exhaustion** | Medium | High | Host OOM under parallelism | RSS alert | Multiplex async tasks inside `srxd`. |
| **Single-vendor API outage halts runs** | High | Medium | Total agent stop | HTTP `5xx` | Multi-provider fallback in `srx-llm`. |
| **Unconfined `Bash` tool execution** | Critical | Medium | Host file/secret loss | Sandbox check | Default-deny `srx-sandbox` jail. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python and TypeScript AI application builders and enterprise Anthropic, Bedrock, Vertex AI, and Microsoft Foundry teams embedding Claude Code loops headlessly. |
| **Positioning & Messaging** | Anthropic pitches `query()`, `ClaudeSDKClient`, `permission_mode`, and in-process `MCP` hooks as the fastest way to reuse Claude Code's editing and compaction loop. |
| **Distribution & Acquisition Channels** | PyPI and npm SDK wheels bundling the closed `claude` binary, `anthropics/claude-agent-sdk-python` (`v0.2.200`, `8,833` stars), and official Anthropic/cloud partner docs. |
| **Pricing, Packaging & Monetization** | Wrapper repo carries `MIT` SPDX, while the bundled CLI falls under Anthropic Commercial Terms and bills token usage through Anthropic, Bedrock, Vertex, or Foundry (`Undisclosed` standalone fee). |
| **Sales Motion & Adoption Loop** | Teams install the Python or TypeScript wheel, wire `ClaudeAgentOptions` (`allowed_tools`, `max_turns`, `skills`), and scale via enterprise cloud billing (`ANTHROPIC_API_KEY` or OIDC). |
| **Ecosystem, Partnerships & Moats** | First-party Claude Code tool-loop fidelity, enterprise Bedrock/Vertex/Foundry auth, and community language wrappers over `claude -p --output-format json` form its moat. |
| **Retention, Expansion & Risks** | Closed binary redistribution conflicts with `MIT` software compliance. Per-session subprocess spawns inflate RAM, and single-vendor lock-in blocks `AirgapLocal` or multi-model routing. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and lock-in removal wedge:** Disqualify `claude-agent-sdk-python` whenever `MIT` release audits catch the bundled proprietary `claude` binary, subprocess RAM spikes, or air-gapped multi-model mandates (`ADR-0001`, `ADR-0006`).
* **Migration path to pure-Rust `MIT` crates:** Rebuild `query()`, compaction, `skills`, and in-process `rmcp` tools inside `srx-agent` (`FF-AGT-003`, `ADR-0002`, `ADR-0004`). Multiplex agents as async Rust tasks in `<50 MB` `srxd` with multi-provider `srx-llm` and `AirgapLocal`.
* **Auditability and governance counter-messaging:** Keep prompts and schemas open in `srx-audit.db` behind fail-closed `Cedar` and `srx-sandbox` boundaries (`ADR-0003`, `ADR-0007`). Let users connect self-installed `claude` strictly as an optional `ACP` escape hatch (`ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven headless ergonomics (`query()`, `permission_mode`, `skills`, and in-process MCP hooks) over the Claude Code tool loop.
* Smooth enterprise authentication paths spanning Anthropic API, Bedrock, Vertex AI, and Azure Foundry.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, embeds, or links `claude-agent-sdk-python` inside its `MIT` workspace (`ADR-0001`, `ADR-0006`).
* **Pure-Rust native harness:** `srx-agent` implements compaction, permission modes, hooks, and in-process MCP tools directly in Rust with multi-provider routing via `srx-llm` (`ADR-0002`, `ADR-0004`, `FF-AGT-003`).
* **User-owned `ACP` escape hatch:** Users who want to use an existing Claude subscription invoke their own user-installed CLI out-of-process over `ACP` without bundling proprietary binaries (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Hiding a closed-source runtime binary inside an `MIT`-labeled SDK wrapper.
* Locking agent execution to a single commercial model vendor's proprietary CLI loop.
* Spawning heavyweight per-session subprocesses instead of multiplexing async Rust tasks under one daemon (`srxd`).

---

## Primary Sources

* [anthropics/claude-agent-sdk-python GitHub repository](https://github.com/anthropics/claude-agent-sdk-python)
* [Claude Agent SDK official documentation](https://docs.claude.com/en/docs/claude-code/sdk)
* [Anthropic commercial terms and policies](https://www.anthropic.com/legal/commercial-terms)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 4, Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
