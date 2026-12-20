# Anthropic Claude Agent SDK

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [anthropics/claude-agent-sdk-python](https://github.com/anthropics/claude-agent-sdk-python)
* **Access & License:** **Mixed / Proprietary core** — Python wrapper repo `anthropics/claude-agent-sdk-python` is **MIT**, while the bundled **Claude Code CLI binary** and runtime execution fall under **Anthropic Commercial Terms (Proprietary)**
* **Language / Stack:** **Python** (and companion TypeScript SDK) spawning a bundled closed-source Claude Code subprocess
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claude Agent SDK** (`anthropics/claude-agent-sdk-python`, `anthropics/claude-agent-sdk-typescript`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-agent-sdk-python` | SPDX `MIT` | release `v0.2.200` | stars `8,828` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Claude Agent SDK wraps the proprietary Claude Code CLI inside async Python and TypeScript APIs so callers reuse Anthropic's editing loop, compaction, and built-in tools without implementing a harness from scratch.

* **Subprocess bridge architecture:** Does not drive the Messages API directly for tool loops; spawns the bundled Claude Code CLI binary and parses structured JSON-line message streams.
* **Async entrypoints:** Provides one-shot `query()` and stateful `ClaudeSDKClient` primitives yielding typed `AsyncIterator` message streams.
* **Bundled CLI binary:** Ships the closed-source Claude Code executable inside the wheel distribution, with `cli_path` allowing custom overrides.
* **Built-in coding toolset:** Delegates `Read`, `Write`, `Edit`, and `Bash` execution plus context compaction to the child CLI process.
* **In-process custom MCP tools:** Lets Python applications expose native functions to Claude as in-process MCP servers without spawning separate sidecar processes.
* **Tool permission controls:** Exposes `allowed_tools`, `disallowed_tools`, and `permission_mode` (for example `'acceptEdits'`) on `ClaudeAgentOptions`.
* **Reasoning & budget knobs:** Configures `system_prompt`, `max_turns`, `thinking`, and `effort` limits per run inside `ClaudeAgentOptions`.
* **Project skill discovery:** Controls which project-local skill directories load into the agent context via the `skills` option.
* **Session transcript mirroring:** Persists and flushes session state externally through `session_store` and `session_store_flush`.
* **Subprocess environment merging:** Injects custom key-value pairs into the spawned CLI through the `env` dictionary on `ClaudeAgentOptions`.
* **Non-Python headless contract:** Documents direct subprocess usage via `claude -p --output-format json` for languages outside Python and TypeScript.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Wrapped subprocess | Spawns the bundled proprietary `claude` CLI binary behind `-p` JSON streams. |
| TUI | Not shipped | Headless SDK library; interactive TUI lives inside the separate Claude Code CLI. |
| Desktop GUI | Not shipped | No desktop app inside the SDK repo. |
| IDE | Not shipped | No direct editor extension inside this package. |
| Web | Not shipped | Server-side SDK only; no web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auth & cloud environment variables:** Reads `ANTHROPIC_API_KEY` plus cloud-provider credentials for Amazon Bedrock, Google Vertex AI, and Microsoft Foundry / Azure AI.
* **Subprocess controls:** `ClaudeAgentOptions.env` merges custom timeout, stall-detection, and proxy variables into the child CLI process; `cli_path` swaps the executable.
* **Community wrappers:** Third-party language bindings (Elixir, Go, Rust) drive `claude -p --output-format json` over stdin/stdout pipes.

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** Anthropic publishes no standalone SDK cold-start latency or idle-RSS benchmarks (`unmeasured` subprocess memory footprint per session).
* **Repository baseline:** `v0.2.200` carries `8,828` GitHub stars with active commits pushed `2026-12-18`.
* **Runtime overhead:** Every active agent session requires a separate host Python runtime plus a bundled Node/native Claude Code child process.

---

## Architectural Trade-offs, Security & User Pain Points

* **Proprietary binary behind an MIT wrapper:** The `MIT` label on `claude-agent-sdk-python` obscures that the executing harness is proprietary and closed-source.
* **Single-vendor lock-in:** Prevents routing subagents across open local models, OpenAI, Gemini, or offline air-gapped endpoints inside the core loop.
* **Opaque prompt & compaction drift:** Changes to bundled CLI versions alter system prompts, compaction behavior, and tool schemas without transparent source diffs.
* **Process sprawl & cost:** Spawning one full CLI subprocess per concurrent agent session inflates RAM and complicates deterministic cancellation or OS sandboxing.
* **Commercial Terms restrictions:** Bundling or redistributing the proprietary CLI binary conflicts with Sharbh's `MIT` license boundary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven headless ergonomics (`query()`, `permission_mode`, `skills`, and in-process MCP hooks) over the Claude Code tool loop.
* Smooth enterprise authentication paths spanning Anthropic API, Bedrock, Vertex AI, and Azure Foundry.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, embeds, or links `claude-agent-sdk-python` inside its `MIT` workspace.
* **Pure-Rust native harness:** `srx-agent` implements compaction, permission modes, hooks, and in-process MCP tools directly in Rust with multi-provider routing via `srx-llm`.
* **User-owned `ACP` escape hatch:** Users who want to use an existing Claude subscription invoke their own user-installed CLI out-of-process over `ACP` without bundling proprietary binaries.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hiding a closed-source runtime binary inside an `MIT`-labeled SDK wrapper.
* Locking agent execution to a single commercial model vendor's proprietary CLI loop.
* Spawning heavyweight per-session subprocesses instead of multiplexing async Rust tasks under one daemon (`srxd`).

---

## Primary Sources

* [anthropics/claude-agent-sdk-python GitHub repository](https://github.com/anthropics/claude-agent-sdk-python)
* [Claude Agent SDK official documentation](https://docs.claude.com/en/docs/claude-code/sdk)
* [Anthropic commercial terms and policies](https://www.anthropic.com/legal/commercial-terms)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 4, Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
