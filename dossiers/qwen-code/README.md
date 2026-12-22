# Qwen Code (`QwenLM/qwen-code`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [QwenLM/qwen-code](https://github.com/QwenLM/qwen-code)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript and Node.js monorepo (forked from Gemini CLI; `packages/cli`, `packages/core`, `packages/acp-bridge`, `packages/sdk-typescript`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Qwen Code**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `QwenLM/qwen-code` | SPDX `Apache-2.0` | release `sdk-typescript-v0.1.59` | stars `31,509` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `qwen` interactive CLI, `qwen serve` daemon, and `qwen mcp approve` trust commands. |
| **TUI** | Full | Ink-based interactive terminal UI with subagents, compaction, and streaming tool approvals. |
| **Desktop GUI** | Full | Packaged desktop application for macOS, Windows, and Linux. |
| **IDE** | Full | Official extensions for VS Code, JetBrains, and Zed connecting via `qwen serve` / `ACP`. |
| **Web** | Full | Companion web session interface backed by `qwen serve` HTTP + SSE. |
| **Mobile** | None | No official mobile coding IDE. |
| **Tablet** | None | No official tablet coding IDE. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Daemon command:** `qwen serve` starts the persistent HTTP + SSE multi-client server wrapping `packages/acp-bridge`.
* **MCP trust gate:** `qwen mcp approve` authorizes external MCP servers inside untrusted directories; strict sandbox modes reject unauthorized network MCP configs outright.
* **Compaction slash commands:** `/compress` and `/compress-fast` summarize active session history inside long coding tasks.
* **Safe execution flag:** `--safe-mode` tightens tool execution permissions and blocks risky commands outside sandboxes.

---

## Core Concepts & Technical Mechanisms

Qwen Code (`sdk-typescript-v0.1.58`) is Alibaba/Qwen's `Apache-2.0` multi-model terminal coding agent and daemon forked from `Gemini CLI`, spanning interactive `Ink` TUI sessions and a persistent `qwen serve` `ACP` bridge.

* **Persistent `qwen serve` daemon:** Runs as a long-lived `HTTP` + `SSE` background service letting `VS Code`, `JetBrains`, `Zed`, browser clients, and SDKs share active sessions.
* **Session multiplexing (`packages/acp-bridge`):** Multiplexes multiple `HTTP` clients over one workspace `ACP` child process using `MultiClientPermissionMediator`, `BridgeFileSystem`, and sequential `promptQueue` locking.
* **Multi-transport `MCP` client (`mcp-client.ts`):** Discovers tools across `stdio`, `SSE`, and `Streamable HTTP` with `DiscoveredMCPTool` boundaries and explicit `qwen mcp approve` trust gating.
* **Layered sandbox backends:** Integrates container runtimes (`Docker`, `Podman`, `gVisor`, `LXC`, `OpenSandbox`) and macOS `Seatbelt` alongside `--safe-mode`.
* **Multi-provider routing:** Supports `Qwen`, `OpenAI`, `Anthropic`, and `Gemini` model APIs rather than locking exclusively to `Qwen` endpoints.
* **Hub-and-spoke subagents:** Declares specialized subagent roles inside `.qwen/agents/` alongside auto-memory, `LSP` context, and sandboxed `Git` worktrees.
* **Built-in compaction commands:** Exposes `/compress` and `/compress-fast` slash commands to trim long sessions without restarting workspaces.
* **Full multi-surface suite:** Ships `qwen` CLI, `Ink` TUI, desktop app (`macOS`/`Windows`/`Linux`), web UI, and `IDE` extensions.
* **`TypeScript` monorepo layout:** Organizes runtime across `packages/cli`, `packages/core`, `packages/acp-bridge`, and `packages/sdk-typescript`.
* **Strict `ACP` attach boundary:** Sharbh spawns `qwen-code` solely behind `stdio` `ACP` — never running a second `Node.js` `HTTP`+`SSE` daemon beside `srxd`.

```mermaid
flowchart LR
  User["BYO-Subscription User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> ACP["stdio ACP Escape Hatch (No Second HTTP Daemon)"]
  ACP --> Qwen["External Qwen Code (Node.js / Gemini CLI Fork)"]
  Alt["Native Sharbh srx-agent + srx-llm"] --> Model["Qwen Cloud API / Local mistral.rs / llama-server / mlx-lm"]
```

---

## Release Notes and Feature Evolution

* **`Gemini CLI` fork lineage:** Forked into `TypeScript`/`Node.js` monorepo adding `qwen serve`, `packages/acp-bridge`, multi-provider routing, and `.qwen/agents/`.
* **`sdk-typescript-v0.1.58` (`31,493` stars, pushed `2026-12-20`):** Daily-active `Apache-2.0` release with `qwen mcp approve`, `/compress`, `/compress-fast`, `--safe-mode`, and layered container/Seatbelt sandboxes.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** via `stdio` `ACP`; native `srx-llm` executes `Qwen` weights directly.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `qwen serve` | Daemon | `HTTP` + `SSE` multi-client daemon | Avoided; single UDS `srxd` daemon |
| `qwen mcp approve` | Trust gate | Approves external `MCP` in repo | Committed-`HEAD` `.srx/` + `Cedar` |
| `/compress` / `/compress-fast` | Compaction | Trims active session history | Cache-safe compaction in `srx-agent` |
| `--safe-mode` | Security | Tightens permissions / sandbox | Default-on `srx-sandbox` jail |
| `.qwen/agents/` | Subagents | Role definitions per workspace | Canonical `.agents/` + DAG IR |

---

## Developer Workflow Analysis

1. **Optional BYO attach:** User with an existing `Qwen` workflow invokes `qwen-code` out-of-process over `stdio` `ACP` behind `srx-sandbox` and `AgentPolicyGate`.
2. **Avoid double daemon:** Sharbh bypasses `qwen serve` `HTTP`+`SSE` so no second `Node.js` daemon competes with peer-credentialed UDS `srxd`.
3. **Native Qwen execution:** Standard sessions run `Qwen` cloud APIs or local quantized `Qwen` weights directly inside `srx-llm` (`mistral.rs`, `llama-server`, `mlx-lm`).
4. **Verify & merge:** Outputs route through `srx-vcs` CoW worktrees and blind `srx-oracle` verification checks.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `31,493` GitHub stars, release `sdk-typescript-v0.1.58`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`QwenLM/qwen-code`).
* **Runtime class:** TypeScript/Node.js monorepo (`packages/cli`, `packages/core`, `packages/acp-bridge`, `packages/sdk-typescript`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or latency comparison between `qwen serve` (Node.js HTTP/SSE) and `srxd` (pure-Rust UDS) (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Node.js` runtime weight:** Cannot link into Sharbh's pure-Rust workspace; spawning `qwen serve` adds a second persistent JS daemon alongside `srxd`.
* **`Gemini CLI` fork debt (pain point):** Tracking upstream `Gemini CLI` refactors creates ongoing `TypeScript` maintenance churn and prompt drift.
* **`HTTP`+`SSE` local attack surface (pain point):** Exposing a local `HTTP`+`SSE` daemon broadens same-user IPC exposure compared with partitioned peer-credentialed Unix sockets.
* **Model-specific tuning:** Default prompts and tool-schema sanitizers cater heavily to `Qwen` API quirks rather than vendor-neutral local models.
* **No unified blind oracle:** Lacks Sharbh's `srx-oracle` holdout isolation, `Refinery` queue, and SQLite circuit breakers.
* **CVEs and advisories:** No specific NVD CVE assignments verified for `sdk-typescript-v0.1.58` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Active `Apache-2.0` agent (`31,493` stars, `sdk-typescript-v0.1.58`); dedicated `acp-bridge`; `qwen mcp approve` trust gate; `/compress` ergonomics; broad sandbox backends. |
| **Weaknesses** | Heavy `Node.js` runtime + second `HTTP`/`SSE` daemon (`qwen serve`); `Gemini CLI` fork churn; Qwen-tuned prompts; no `srx-oracle` holdout gate. |
| **Opportunities** | Supporting `stdio` `ACP` opt-in `Interop` while executing `Qwen` cloud/local weights natively in `srx-llm` (`mistral.rs`, `llama-server`, `mlx-lm`). |
| **Threats** | Same-user local `HTTP`+`SSE` IPC exposure if `qwen serve` runs open beside `srxd` and prompt drift from `Gemini CLI` rebases. |

### Strategic Takeaways

* **SO:** Run `Qwen` cloud APIs and local quantized weights natively inside `srx-llm` + `srx-agent` with zero `Node.js` daemon (`FF-AGT-003`).
* **WO:** Attach user-installed `qwen-code` strictly over `stdio` `ACP` behind `AgentPolicyGate`, `srx-sandbox`, and the host egress proxy.
* **ST:** Never run `qwen serve` `HTTP`+`SSE` beside Sharbh's peer-credentialed Unix-socket `srxd` (`ADR-0001`, `ADR-0006`).
* **WT:** Require explicit trust approval (`qwen mcp approve` / `Cedar`) before any untrusted repo loads network `MCP` servers.

---

## Competitive Positioning and TCO

| Dimension | `qwen-code` (`Interop` CLI) | `qwen serve` (2nd Daemon) | `Sharbh` (`srx-agent` + `srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`BYO` API) | `Apache-2.0` (`Node.js`) | `MIT` core (`$0` + `BYOK`) | Zero `Node.js` |
| **Idle Footprint** | External `Node.js` proc | Extra `HTTP`+`SSE` daemon | `<50 MB` single UDS `srxd` | Single daemon |
| **Offline / Air-Gap** | Needs local endpoint | Local + `HTTP` surface | Full `AirgapLocal` default | Native local |
| **Local Weights** | Via external server | Via external server | `mistral.rs`/`llama-server`/`mlx-lm` | First-party |
| **Sharbh Status** | Optional `stdio` `ACP` | Avoided | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Qwen Ecosystem Dev** | Run `qwen-code` inside Sharbh. | Avoid double `HTTP`+`SSE` daemons. | Zero via `stdio` `ACP`. | Sandboxed `ACP` `Interop` slot. |
| **Local Quantized User** | Run local `Qwen` weights offline. | External `Node.js` glue overhead. | Low; reuse local GGUF/MLX. | Native `srx-llm` backends. |
| **Security Engineer** | Restrict untrusted network `MCP`. | Local `HTTP` IPC widens exposure. | Zero; fail-closed default. | UDS `srxd` + `Cedar` trust gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Same-user process hits local `qwen serve`. | Avoid `qwen serve` in `srx`. | Peer-credentialed UDS in `srxd`. |
| **Tampering** | Untrusted repo registers malicious `MCP`. | `qwen mcp approve` gate. | Committed-`HEAD` `.srx/` + `Cedar`. |
| **Repudiation** | Disputed tool edit across multiplexed clients. | `MultiClientPermissionMediator`. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | Prompt leaks secrets to third-party API. | `--safe-mode` option. | `AirgapLocal` + `srx-redact` proxy. |
| **Denial of Service** | `promptQueue` deadlock / unbounded session. | `/compress` / `/compress-fast`. | Cache-safe compaction + breakers. |
| **Elevation of Privilege** | Unsandboxed shell escapes CLI wrapper. | Container / `Seatbelt` modes. | Default-on `srx-sandbox` jail. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Same-user IPC hijack on `qwen serve`** | High | Medium | Unauthorized session call | Open port check | Disable `qwen serve`; use `stdio` `ACP`. |
| **`Gemini CLI` rebase breaks `acp-bridge`** | Medium | Medium | `Interop` attach error | Protocol error | Fall back to native `srx-agent`. |
| **Untrusted repo injects network `MCP`** | Critical | Medium | Data exfil or RCE | Trust gate block | Require explicit `Cedar` approval. |
| **High RAM from second `Node.js` daemon** | Medium | High | Laptop memory pressure | RSS monitor | Single `<50 MB` pure-Rust `srxd`. |
| **Qwen-tuned sanitizer drops tool field** | Low | Medium | Broken non-Qwen model call | Tool error | Vendor-neutral `srx-llm` IR. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers in the Alibaba/Qwen ecosystem and multi-surface teams across CLI, `Ink` TUI, Desktop, Web, VS Code, JetBrains, and Zed. |
| **Positioning & Messaging** | Open `Apache-2.0` multi-model coding agent (`sdk-typescript-v0.1.59`, forked from `Gemini CLI`) with `qwen serve` session multiplexing and `packages/acp-bridge`. |
| **Distribution & Acquisition Channels** | `QwenLM/qwen-code` (`31,509` stars), npm TypeScript monorepo packages, desktop installers (`macOS`, `Windows`, `Linux`), IDE extensions, and `qwen.ai`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source client monorepo paired with BYO API keys across `Qwen`, `OpenAI`, `Anthropic`, and `Gemini`; Qwen Cloud API pricing remains `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Zero-cost `qwen` CLI and IDE extensions onboard developers quickly; `.qwen/agents/` roles and `/compress` workflows deepen ecosystem pull toward Qwen endpoints. |
| **Ecosystem, Partnerships & Moats** | Broad IDE and `ACP` reach plus layered `Docker`, `Podman`, `gVisor`, `LXC`, `OpenSandbox`, and `Seatbelt` sandboxing drive adoption across enterprise laptops. |
| **Retention, Expansion & Risks** | Heavy `Node.js` footprint, `Gemini CLI` fork-rebase churn, Qwen-tuned tool sanitizers, and local `qwen serve` HTTP/SSE IPC exposure push power users to unified Rust daemons. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Attach user-installed `qwen-code` strictly out-of-process over `stdio` `ACP` behind `AgentPolicyGate`, `srx-sandbox`, and host egress rules (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Zero-lock-in path:** Run `Qwen` cloud APIs and local quantized `Qwen` weights natively inside `srx-llm` (`mistral.rs`, `llama-server`, `mlx-lm`) and `srx-agent` with zero `Node.js` daemon (`ADR-0002`, `ADR-0005`).
* **Boundary messaging:** Bypass `qwen serve` HTTP/SSE completely so Sharbh keeps one peer-credentialed UDS `srxd` control plane (`ADR-0003`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `Apache-2.0` multi-model CLI offering a dedicated `packages/acp-bridge`, `qwen serve` session multiplexer, `qwen mcp approve` trust gating, and broad sandbox options.
* Thoughtful `/compress` and `/compress-fast` compaction ergonomics plus multi-IDE reach.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop`:** Attached strictly out-of-process via `stdio` `ACP` behind `AgentPolicyGate`, `srx-sandbox`, and the host egress proxy — zero Node.js inside core (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Direct pure-Rust Qwen execution:** Runs Qwen cloud APIs or local quantized Qwen weights natively through `srx-llm` (`mistral.rs`, `llama-server`, `mlx-lm`) and `srx-agent` (`ADR-0002`, `ADR-0005`).
* **Single UDS control plane:** Replaces `qwen serve` HTTP/SSE with Sharbh's single peer-credentialed, capability-tokened Unix-socket `srxd` (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No second Node.js HTTP/SSE daemon running beside `srxd`.
* No Gemini CLI TypeScript fork churn inside Sharbh's primary pure-Rust execution engine.
* No untrusted network MCP servers sneaking past sandbox trust policies.

---

## Primary Sources

* [QwenLM/qwen-code GitHub repository](https://github.com/QwenLM/qwen-code)
* [Qwen Code documentation](https://qwen.ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
