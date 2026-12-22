# VS Code Copilot Agent Mode

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [microsoft/vscode-copilot-chat](https://github.com/microsoft/vscode-copilot-chat)
* **Access & License:** Client extension **MIT** *(archived `2026-05-20` as components moved into VS Code core)*; official VS Code binary, Copilot cloud inference, and marketplace **Proprietary**
* **Language / Stack:** TypeScript / `Electron` (VS Code extension host) + `MIT` client extension + `MCP` `stdio`/HTTP clients
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VS Code Copilot Agent Mode** (`microsoft/vscode-copilot-chat`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/vscode-copilot-chat` | SPDX `MIT` | release `v0.43.0` | stars `9,928` | pushed `2026-05-20` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| **CLI** | None | Separate terminal product (`github/copilot-cli`); this extension ran inside VS Code only. |
| **TUI** | None | No standalone terminal UI inside `microsoft/vscode-copilot-chat`. |
| **Desktop GUI** | Indirect | Rendered inside the Electron VS Code desktop workbench. |
| **IDE** | Full | Primary VS Code extension delivering Ask, Edit, and Agent modes, diagnostics, terminals, and diff panes. |
| **Web** | Indirect | Compatible with browser-based VS Code (`vscode.dev` / Codespaces) where supported. |
| **Mobile** | None | No native mobile app inside this repository. |
| **Tablet** | Partial | Accessible indirectly via browser Codespaces sessions; no native tablet layout. |
| **TV** | None | No TV display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Workspace `MCP` discovery:** Reads `.vscode/mcp.json` using `"servers"` or `"mcpServers"` keys alongside user-level MCP registries.
* **Agent mode toggles:** Controlled in `settings.json` via `github.copilot.chat.agent.enabled` and `github.copilot.chat.experimental.codeAgents`.
* **Repo instruction discovery:** Reads project-level Markdown instruction files under `.github/copilot-instructions.md` and compatible custom skill paths.
* **MIT open client split:** Separated orchestration, prompt layout, and MCP plumbing (`MIT`) from proprietary VS Code builds and Copilot cloud inference.
* **Archived repo notice:** Active updates after `2026-05-20` land inside `microsoft/vscode` rather than standalone `vscode-copilot-chat` (`v0.43.0`).

---

## Core Concepts & Technical Mechanisms

Microsoft open-sourced `microsoft/vscode-copilot-chat` (`v0.43.0`, now `ARCHIVED` after `2026-05-20` as components transitioned natively into VS Code core) under the `MIT` license, separating client-side prompt/agent orchestration from proprietary Copilot cloud inference and VS Code packaging.

* **Unified Ask / Edit / Agent loop:** Shares one tool-calling state machine across Q&A, targeted edits, and autonomous multi-file Agent mode with codebase search, file patching, and terminal runs.
* **Diagnostic self-correction:** Feeds compiler, linter, and test diagnostics automatically back into the agent loop so edits self-repair without manual copy-paste turns.
* **Next Edit Suggestions and ghost text:** Predicts subsequent logical code edits inline alongside traditional `Tab`-accepted ghost-text completions.
* **Inline chat (`Ctrl+I` / `Cmd+I`):** Scopes targeted function refactors, docstrings, or error handling straight inside the active editor buffer.
* **Native `MCP` client discovery:** Connects workspace-configured `stdio` and remote HTTP `MCP` servers (including the `MIT` local GitHub `MCP` server) inside `.vscode/mcp.json`.
* **Multi-harness coordination:** Evolved toward running multiple agent harnesses (`Copilot`, `Claude`, `Codex`) inside VS Code while preserving shared context.
* **Custom instructions and personas:** Loads repo-scoped instruction files, prompt templates, and custom agent skills to steer behavior.
* **Open prompt/telemetry auditability:** Open-sourcing client code exposed exact system-prompt construction, context collection, and telemetry hooks for external inspection.
* **Archived standalone repo transition:** `microsoft/vscode-copilot-chat` became read-only on `2026-05-20` as Microsoft folded core features directly into `microsoft/vscode`.
* **Proprietary service split:** Underlying hosted LLMs, semantic search indices, seat billing, and official VS Code binaries remain closed commercial products.

```mermaid
flowchart LR
  User["Developer (VS Code Electron Host)"] --> Loop["Ask / Edit / Agent Loop (MIT Extension, Archived v0.43.0)"]
  Loop --> Diag["Editor Diagnostics + Inline Diffs + Terminal"]
  Loop --> MCP["MCP Servers (.vscode/mcp.json)"]
  Loop --> Cloud["Proprietary GitHub Copilot Cloud API"]
  Loop --> Multi["Optional External Harnesses (Claude / Codex)"]
```

---

## Release Notes and Feature Evolution

* **`v0.43.0` (`pushed 2026-05-20`, `9,930` stars, `ARCHIVED`):** Final standalone release before Microsoft archived `microsoft/vscode-copilot-chat` and folded core agent code directly into `microsoft/vscode`.
* **MCP and Agent Mode consolidation:** Unified Ask, Edit, and Agent execution around shared workspace `.vscode/mcp.json` discovery and automatic diagnostic retry loops.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Options | Sharbh Mapping |
| --- | --- | --- | --- |
| **Agent mode enable** | `settings.json` `github.copilot.chat.agent.enabled` | Boolean enabling multi-step Agent Mode | `srx-agent` execution mode toggle |
| **Experimental code agents** | `settings.json` `github.copilot.chat.experimental.codeAgents` | Opt-in flag for newer code-agent features | Feature-gated `srx` profiles |
| **Workspace MCP config** | `.vscode/mcp.json` (`"servers"` / `"mcpServers"`) | Registers local `stdio` and remote HTTP MCP servers | `srx-mcp` lazy server registry |
| **Tool confirmation** | VS Code UI auto-approve dialogs | Extension-level prompt before tool calls | `Cedar` `AgentPolicyGate` + OS sandbox |

---

## Developer Workflow Analysis

1. **Workspace setup:** Developer opens a repository in VS Code and adds `stdio` or HTTP tool servers inside `.vscode/mcp.json`.
2. **Mode selection:** Developer switches between Ask (read-only questions), Edit (scoped changes), and Agent (autonomous multi-file loop).
3. **Multi-file execution:** Agent searches code, applies patches, and executes terminal commands through VS Code's extension host.
4. **Self-correction cycle:** Diagnostics from compilers and linters feed back into the state machine automatically until errors clear.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,930` GitHub stars, final archived release `v0.43.0`, pushed `2026-05-20`, status `ARCHIVED`, license `MIT`.
* **Runtime footprint:** Electron plus VS Code extension host idle RSS remains unmeasured inside Sharbh's CI harness relative to `srxd` (`<50 MB`).
* **Benchmark note:** Sharbh contains no measured typing-latency or task-success benchmark comparing VS Code Copilot Agent Mode against `srx-agent`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on extension-level confirmation dialogs inside the unsandboxed VS Code extension host; lacks OS-level `Landlock`/`Seatbelt`/microVM confinement around child terminals or `Cedar` deny-wins policy mediation.
* **CVEs and advisories:** No standalone repository-wide CVE list curated here as of `2026-12-20`; archived status stops independent maintenance on this repo.
* **Proprietary backend coupling (pain point):** Core inference, billing, semantic search, and telemetry stay bound to GitHub Copilot cloud endpoints.
* **`Electron` / `Node.js` bloat:** Duplicates Chromium and extension-host runtimes per workspace window, far exceeding Sharbh's `<50 MB` idle `srxd` target.

---

## Architectural Trade-offs and Limitations

* **Proprietary host and inference boundary:** Official VS Code packaging, Copilot inference, semantic search, and seat licensing stay closed-source and subscription-gated.
* **Electron / TypeScript runtime weight:** Executes inside VS Code's Chromium/Node.js extension host rather than a single native Rust binary.
* **Archived standalone repo:** Tracking `vscode-copilot-chat` freezes at `v0.43.0`; active changes live inside monolithic `microsoft/vscode`.
* **No host-level egress or policy kernel:** Lacks `Cedar` deny-wins policy checks, OS-level `Landlock`/microVM sandboxing across child terminals, or blind holdout verification (`srx-oracle`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean unified Ask / Edit / Agent state machine sharing patch, context, and diagnostic loops. | Standalone `vscode-copilot-chat` repo archived `2026-05-20` (`v0.43.0`), moving into `microsoft/vscode`. |
| Automatic compiler/linter/test diagnostic self-correction cuts manual fix-up turns sharply. | Heavy `Electron` / `Node.js` extension host duplicates Chromium RAM per workspace window. |
| `MIT` open client source exposed system prompts, telemetry hooks, and `.vscode/mcp.json` plumbing. | Official VS Code binary, semantic search, billing, and cloud inference remain proprietary. |
| Supports Next Edit Suggestions, inline `Ctrl+I`/`Cmd+I` chat, and multi-harness routing (`Claude`, `Codex`). | Extension-level confirmation dialogs lack `Landlock`/`Seatbelt`/microVM or `Cedar` sandboxing. |

| Opportunities | Threats |
| :--- | :--- |
| Build a pure-Rust Ask/Edit/Agent loop inside `srx-agent` wired directly to `srx-index` LSP and `ast-grep-core`. | Relying on proprietary Copilot cloud inference locks teams into seat billing and cloud telemetry. |
| Pair local-first routing (`srx-llm`: `mistral.rs`, `Candle`, `mlx-lm`, `Ollama`) with KV-cache prefix stability. | Dialog-only auto-approve prompts invite prompt-injection escapes inside unsandboxed terminals. |
| Confine every `MCP` server (`.vscode/mcp.json`-style) inside `srx-sandbox` under single-hop `AgentPolicyGate`. | Tracking an archived standalone repo freezes features unless upstreamed into monolithic `microsoft/vscode`. |
| Add blind holdout `srx-oracle` verification alongside automatic linter/compiler self-correction loops. | Per-window `Electron` memory bloat starves local builds, Docker stacks, and local LLM RAM. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Recreate the unified Ask/Edit/Agent loop and automatic diagnostic self-correction inside pure-Rust `srx-agent` with `srx-verify` Tier 0 (`<200 ms`).
* **WO (Weaknesses + Opportunities):** Eliminate `Electron`/`Node.js` overhead and proprietary cloud coupling using `srx-llm` local inference and optional BYOK keys.
* **ST (Strengths + Threats):** Keep `.vscode/mcp.json`-style transparency while upgrading dialog-only prompts to `Cedar` + `Tier2OsSandbox` confinement.
* **WT (Weaknesses + Threats):** Never couple core agent execution to archived extension repos, closed IDE binaries, or unsandboxed extension hosts.

## Competitive Positioning and TCO

| Dimension | VS Code Copilot (`v0.43.0`, archived) | Direct Rivals (`cursor` / `jetbrains-air`) | Sharbh (`srx-agent` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` client (archived); Copilot cloud seat billing and official VS Code proprietary. | `cursor`: seat + usage tiers. `air`: JetBrains `2026.3` + BYO/credits. | `MIT` pure-Rust core; zero seat fee with local `srx-llm` or BYOK. |
| **Idle Footprint** | `Electron` + extension-host RSS `unmeasured` inside Sharbh CI. | `cursor`: Electron. `air`: JVM IntelliJ Platform. | `<50 MB` idle `srxd` + zero `Electron`/`Node.js` extension host. |
| **Offline / Air-Gap** | Cloud-bound Copilot inference, semantic search, and telemetry. | `cursor`: cloud-bound. `air`: BYO local ACP possible. | 100% air-gapped local inference + `srx-index` + `ast-grep-core`. |
| **Extensibility** | `.vscode/mcp.json`, `.github/copilot-instructions.md`, VS Code extensions. | `.cursor/` rules or `ACP` + `MCP`. | `.agents/` rules, `SKILL.md`, `MCP`, `ACP` v2, and `WASI 0.3`. |
| **Governance / License** | Client `MIT` (archived `2026-05-20`); VS Code binary & cloud proprietary. | Proprietary closed-source products. | `MIT` core repo with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **VS Code Power User** | Run Ask/Edit/Agent loops with automatic compiler/lint repair and `MCP` tools. | Dialog-only approvals, cloud lock-in, and heavy per-window `Electron` RAM. | Low: `.vscode/mcp.json` and `.github/copilot-instructions.md` migrate cleanly. | Native `srx-agent` + `srx-index` LSP + Tier 0 `<200 ms` self-repair. |
| **Multi-Harness Developer** | Switch cleanly between `Copilot`, `Claude`, and `Codex` inside one workspace. | Standalone extension archived; core code folded into monolithic `microsoft/vscode`. | Low: `MCP` servers and open instructions transfer across ADEs. | Vendor-neutral `srx-agent` + optional `ACP` v2 escape hatches. |
| **Security-Conscious Org** | Audit prompt construction and enforce hard OS sandboxes around agent terminals. | Unsandboxed extension host relies on UI dialogs rather than kernel jails. | Medium: enterprise Copilot seat contracts and telemetry policies. | Open `MIT` Rust core + `Cedar` + `Landlock`/`Seatbelt`/microVM. |

## STRIDE Threat Model

| Threat Category | Attack Vector in VS Code Copilot | Current Mitigation (`v0.43.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted `.vscode/mcp.json` registers rogue local `stdio` or HTTP MCP server. | Workspace UI confirmation prompts. | Fail-closed repo trust gate + pinned absolute binary paths in `srx-mcp`. |
| **Tampering** | Prompt injection in repo or MCP output approves unintended terminal edits. | Extension-level UI auto-approve confirmation dialogs. | Enforce `Cedar` deny-wins policies + `TrustRank::ToolOutput` taint rules. |
| **Repudiation** | Multi-step autonomous edits run across terminal/files with fragmented logs. | Editor history and cloud telemetry hooks. | Hash-chained `srx-audit` WAL binding prompts, tool spans, and diffs. |
| **Information Disclosure** | Repo snippets and prompts upload to proprietary Copilot cloud endpoints. | Enterprise policy toggles; cloud inference remains default. | Default `AirgapLocal` routing via `srx-llm` + secret-redacting egress proxy. |
| **Denial of Service** | Diagnostic self-correction loops spin infinitely on flaky tests or lint errors. | Manual user stop inside chat panel. | Five hard `srx-flow` circuit breakers cap retries, tokens, spend, and time. |
| **Elevation of Privilege** | Child terminal command executes with full unsandboxed extension-host UID. | UI dialog confirmation only; zero OS sandbox boundary. | Mandatory `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` jail. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Archived repo freezes standalone updates** | Medium | High | Security/spec fixes diverge from `microsoft/vscode`. | GitHub `ARCHIVED` status (`2026-05-20`). | Track `microsoft/vscode` only; keep Sharbh independent in pure Rust. |
| **Dialog-only approval bypassed by prompt fatigue** | Critical | High | User clicks approve on malicious shell or MCP call. | Unexpected write outside repo or egress alert. | Replace dialogs with `Cedar` + `srx-sandbox` fail-closed confinement. |
| **Self-correction loop burns quota on flaky test** | Medium | High | Repeated patch-test retries exhaust API allowance. | Retry counter spike inside Agent panel. | Trip `srx-flow` retry/dollar circuit breaker and escalate cleanly. |
| **Per-window `Electron` bloat exhausts laptop RAM** | Medium | High | Slow builds and sluggish editor typing on multi-repo work. | High OS memory pressure across renderer PIDs. | Replace `Electron` with native `gpui` desktop and `<50 MB` `srxd`. |
| **Untrusted `.vscode/mcp.json` runs hostile binary** | Critical | Medium | Arbitrary host execution on opening cloned workspace. | Repo trust check blocking unapproved MCP server. | Quarantine repo config; spawn approved servers strictly in sandbox. |
| **Cloud outage halts core coding assistance** | Medium | Medium | Loss of Ask/Edit/Agent turns during service disruption. | HTTP `5xx` / timeout errors from Copilot API. | Fall back directly to local `srx-llm` weights (`mistral.rs`/`llama-server`). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Existing VS Code developers and enterprise engineering organizations standardizing on Microsoft and GitHub toolchains across desktop and Codespaces (`vscode.dev`). |
| **Positioning & Messaging** | Positions Ask, Edit, and Agent modes as unified multi-file coding inside VS Code with automatic compiler/lint repair and `.vscode/mcp.json` extensibility. |
| **Distribution & Acquisition Channels** | Ships natively inside proprietary `microsoft/vscode` builds and the VS Code Marketplace after archiving standalone `microsoft/vscode-copilot-chat` (`v0.43.0`, `9,928` stars) on `2026-05-20`. |
| **Pricing, Packaging & Monetization** | Pairs an `MIT` client design (now archived) with proprietary seat and usage-based GitHub Copilot cloud subscriptions (`Undisclosed` enterprise contract pricing). |
| **Sales Motion & Adoption Loop** | Lands via inline `Ctrl+I`/`Cmd+I` chat and Next Edit Suggestions, then expands into Agent Mode, `.github/copilot-instructions.md`, and multi-harness routing (`Claude`, `Codex`). |
| **Ecosystem, Partnerships & Moats** | Anchored by the VS Code extension marketplace, GitHub repository context, proprietary semantic search cloud indices, and `MCP` tool discovery. |
| **Retention, Expansion & Risks** | Retains users via zero-install VS Code defaults; risks include Electron per-window RAM bloat, dialog-only approval fatigue, cloud lock-in, and archived standalone source. |

### Sharbh Counter-GTM Playbook

* Target teams hitting Electron per-window memory limits, Copilot cloud seat lock-in, or prompt-fatigue risks from unsandboxed extension-host terminal dialogs.
* Migrate `.vscode/mcp.json` and `.github/copilot-instructions.md` into `srx-mcp` (`rmcp` + `agentgateway`) and `srx-agent`. Pair `<200 ms` `srx-verify` Tier 0 self-repair (`ast-grep-core` + `srx-index`), `srx-llm` routing, and `srx-oracle` holdouts inside `<50 MB` `srxd`.
* Deliver unified Ask/Edit/Agent execution in pure `MIT` Rust (`gpui` desktop) with `Cedar` `AgentPolicyGate`, `Tier2OsSandbox`/`Tier1MicroVm` jails, `srx-flow` circuit breakers, and zero proprietary IDE lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Sharing one tool-calling state machine across Ask, Edit, and Agent modes avoids duplicating patch and context plumbing.
* Automatic lint/compiler diagnostic self-correction cuts manual fix-up turns sharply.
* Open-sourcing client logic under `MIT` enabled transparent inspection of prompt engineering and `MCP` integration.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust Ask/Edit/Agent engine:** Implements a unified tool loop inside `srx-agent` wired directly to `srx-index` `LSP` diagnostics, `MIT` `ast-grep-core` checks, and Tier 0 (`<200 ms`) verification gates—zero `Electron` or VS Code host overhead.
* **Local-first multi-provider routing:** Routes via `srx-llm` (`mistral.rs`, `Candle`, `mlx-lm`, `Ollama`, `llama-server`, or `BYOK`) with deterministic prompt-cache prefix ordering and zero mandatory Copilot subscription.
* **Single-hop `AgentPolicyGate` + OS sandbox:** Confines every `MCP` call (`rmcp` + `agentgateway`) and terminal invocation inside `srx-sandbox` under Z3-checked `Cedar` policies and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* No coupling of core agent loops to proprietary VS Code builds, cloud inference billing, or telemetry services.
* No `Electron`/`Node.js` memory overhead duplicated per workspace window.
* No dialog-only safety replacing kernel sandboxing and non-rewindable audit ledgers.

---

## Primary Sources

* [microsoft/vscode-copilot-chat archived GitHub repository](https://github.com/microsoft/vscode-copilot-chat)
* [microsoft/vscode main repository](https://github.com/microsoft/vscode)
* [VS Code Copilot Agent Mode documentation](https://code.visualstudio.com/docs/copilot/chat/chat-agent-mode)
* [VS Code MCP Server Configuration](https://code.visualstudio.com/docs/copilot/chat/mcp-servers)

---

## Cross-References

* [GitHub Copilot CLI Dossier](../github-copilot-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
