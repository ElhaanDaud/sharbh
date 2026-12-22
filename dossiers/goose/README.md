# Goose (`aaif-goose/goose`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [aaif-goose/goose](https://github.com/aaif-goose/goose) *(formerly `block/goose`; governed by Linux Foundation AAIF)* | [goose-docs.ai](https://goose-docs.ai)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** core harness (`oi-kit`, `tokio` actors, native `OTLP`) + `MCP` / `MCP Apps` extensions + YAML Recipes + Electron desktop wrapper
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aaif-goose/goose` | SPDX `Apache-2.0` | release `v1.64.0` | stars `57,965` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pure-Rust interactive and headless CI runner executing YAML Recipes and MCP extensions. |
| **TUI** | Partial | Terminal session REPL driven by the Rust CLI binary. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop shell rendering interactive **MCP Apps** forms and buttons. |
| **IDE** | Companion | Exposes `ACP` mode so external editors (Zed, JetBrains) attach directly to Goose. |
| **Web** | Partial | Local web/desktop previews; `MCP Apps` render sandboxed UI widgets inside Goose Desktop. |
| **Mobile** | None | No first-party native mobile app. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Org transfer verified:** Upstream repository migrated from `block/goose` to **`aaif-goose/goose`** under the Linux Foundation **Agentic AI Foundation (AAIF)**.
* **Declarative Recipes (YAML):** Packages system prompts, required MCP extensions, typed parameters, retry policies, and subrecipes into Git-versioned YAML files.
* **Modular `oi-kit` extraction:** Factors core agent execution primitives into reusable Rust building blocks (`oi-kit`).
* **Native `OTLP` export:** Emits OpenTelemetry traces and metrics covering token burn, session duration, and tool-call latency.

---

## Core Concepts and Technical Mechanisms

* **No-framework Rust runtime (`tokio`):** Avoids bloated third-party Python orchestration frameworks in favor of a direct `tokio` async actor loop with `Arc`/`Mutex` state and schema-validated structured outputs.
* **MCP-everything extension model:** Connects `70+` built-in extensions and community MCP servers rather than proprietary plugin APIs, exposing tools, data sources, and interactive **MCP Apps** UI panels.
* **Version-controlled YAML Recipes:** Turns repeatable engineering workflows (triage, migrations, doc audits) into shareable declarative artifacts executable identically in local shells and CI/CD pipelines.
* **Parallel and sequential subagents:** Spawns isolated subagent instances with scoped extension allowlists and subrecipe profiles so specialized tasks do not pollute primary conversation context.
* **Defense-in-depth checks:** Combines prompt-injection heuristics, permission gates, sandboxed Code Mode execution, and adversarial reviewer loops.
* **ACP compatibility:** Acts as an ACP agent server so external editors reuse Goose sessions and MCP configs.
* **Three-mode permission matrix:** Supports `auto`, `approve`, and `smart_approve` via `GOOSE_MODE` or `/mode` to tune confirmation friction to task risk.
* **Layered context resolution:** Reads `AGENTS.md` then `.goosehints`, with global `~/.config/goose/.goosehints` and `CONTEXT_FILE_NAMES` override support.
* **YAML provider and secret split:** Separates gateway definitions (`config.yaml`), approval rules (`permission.yaml`), and credentials (`secrets.yaml`) under `~/.config/goose/`.
* **CLI recipe validation:** Verifies YAML Recipe schemas and parameter contracts via `goose recipe validate` before running `goose run --recipe`.

```mermaid
flowchart LR
    Cli["goose CLI / Desktop / ACP Host"] --> Core["Rust Core (oi-kit + tokio actors)"]
    Recipe["YAML Recipes + Subrecipes"] --> Core
    Core --> Sub["Isolated Subagents"]
    Core --> Mcp["70+ MCP Extensions + MCP Apps"]
    Core --> Otel["Native OTLP Traces & Metrics"]
```

---

## Release Notes and Feature Evolution

* **`v1.61.0` – `v1.64.0` (Dec 2026, AAIF Governance):** Following transfer from `block/goose` to Linux Foundation **AAIF** (`aaif-goose/goose`), added complete **ACP** server support (hosting inside Zed, JetBrains, and VS Code), declarative YAML provider specs for custom gateways, improved session imports and compaction, refined tool-approval states, and Databricks/OAuth token fixes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** `~/.config/goose/config.yaml` (macOS/Linux) or `%APPDATA%\Block\goose\config\config.yaml` (Windows), alongside companion `permission.yaml` and `secrets.yaml`.
* **Key YAML fields:** `active_provider`, `providers:`, `mcpServers:`, `GOOSE_TEMPERATURE`, and `GOOSE_MAX_TOKENS`.
* **Execution modes (`GOOSE_MODE` or `/mode`):**
  * `auto` (default): runs edits, shell commands, and tools autonomously without prompts.
  * `approve`: pauses for manual confirmation before every tool call.
  * `smart_approve`: auto-approves read-only/low-risk calls and prompts on structural writes.
* **Context files:** Reads `AGENTS.md` then `.goosehints` (global `~/.config/goose/.goosehints`); override search list with `CONTEXT_FILE_NAMES='["CLAUDE.md",".goosehints","AGENTS.md"]'`.
* **Recipes CLI:** `goose recipe validate recipe.yaml` and `goose run --recipe recipe.yaml --params key=value`.

---

## Developer Workflow Analysis

1. **Extension and hint setup:** Developer configures MCP servers in `config.yaml` and repo guidelines in `AGENTS.md` or `.goosehints`.
2. **Mode selection:** Developer toggles `/mode` between `approve`, `smart_approve`, and `auto` matching task risk.
3. **Interactive or Recipe run:** For repeatable tasks (migrations, triage, audits), developer validates and runs a Git-versioned YAML Recipe with typed `--params`.
4. **Subagent delegation:** Goose spawns scoped subagents with restricted extension allowlists to protect main context.
5. **Telemetry & editor hosting:** Native `OTLP` exports token/latency traces; external IDEs attach directly via `ACP`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `57,915` GitHub stars (`aaif-goose/goose`, `v1.64.0`, pushed `2026-12-19`).
* **Extension ecosystem:** `70+` built-in MCP extensions alongside community servers.
* **Idle RSS and startup:** Exact CLI idle RSS and `oi-kit` latency vs. Sharbh `srx-agent` remain `Unmeasured` inside Sharbh's benchmark harness (note desktop shell uses Electron).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on human-in-the-loop permission prompts, prompt-injection heuristics, and optional sandboxed Code Mode. Local host extensions still execute inside host user context unless externally containerized or OS-jailed.
* **CVEs and advisories:** No critical core Rust memory-corruption CVEs disclosed in NVD summaries as of `2026-12-20`; primary risk tracks untrusted third-party MCP server descriptions and broad local extension permissions.
* **Electron desktop weight (pain point):** Ships an Electron shell for Goose Desktop despite having a lean pure-Rust agent core.
* **No local multi-worktree DAG or blind oracle (pain point):** Recipes orchestrate sequential/parallel subagents inside one workspace rather than CoW worktrees, `Refinery` merge queues, and isolated `srx-oracle` custody.

---

## Architectural Trade-offs and Limitations

* **Desktop shell mismatch:** Pairing a pure-Rust engine with an Electron desktop UI forfeits native `<50 MB` idle RSS on desktop.
* **Heuristic vs. formal policy:** Prompt-injection detection and adversarial LLM review cannot guarantee the deterministic invariants of Z3-analyzable `Cedar` policies.
* **No integrated editor, LSP, or VCS stack:** Focuses strictly on general-purpose agent execution and MCP extensions.
* **Repo migration tracking:** Downstream tooling referencing `block/goose` should update to `aaif-goose/goose`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure-Rust `tokio` agent core (`oi-kit`) avoids heavy Python orchestration frameworks and keeps CLI overhead small. | Desktop shell uses Electron despite the Rust backend, forfeiting `<50 MB` idle desktop memory budgets. |
| Governed by Linux Foundation AAIF (`aaif-goose/goose`) under `Apache-2.0` with `57,915` stars and active releases (`v1.64.0`). | Relies on heuristic prompt-injection checks and LLM reviewer loops instead of Z3-analyzable `Cedar` policies. |
| Native `OTLP` tracing and `70+` built-in `MCP` extensions plus interactive `MCP Apps` UI widgets. | Orchestrates subagents inside one workspace without CoW worktrees, `Refinery` merge queues, or blind oracle gates. |
| Git-versioned YAML Recipes with `goose recipe validate` enable reproducible local and CI workflows. | Repository transfer from `block/goose` to `aaif-goose/goose` creates stale links across third-party docs and scripts. |

| Opportunities | Threats |
| :--- | :--- |
| Reuse `oi-kit` or compatible `Apache-2.0` primitives behind Sharbh's `LlmTransport` trait (`ADR-0002`, `ADR-0004`). | Untrusted third-party `MCP` server descriptions expand prompt-injection risk when extensions run with host privileges. |
| Standardize `MCP Apps` widget rendering with graceful TUI fallback across multi-surface ADEs. | Model-vendor CLIs (`codex-cli`, `claude-code`, `gemini-cli`) bundle first-party subscriptions and deep model tuning. |
| Expand YAML Recipe schemas into portable enterprise automation packs across Zed, JetBrains, and CI runners. | Electron Chromium CVEs and supply-chain updates increase ongoing desktop maintenance cost. |
| Grow neutral multi-vendor enterprise adoption under Linux Foundation AAIF governance. | Lack of native multi-worktree fleet scheduling pushes power users toward dedicated orchestrators. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Evaluate `oi-kit` (`Apache-2.0`) and native `OTLP` event shapes as `Foundation` inputs inside `srx-agent` while keeping Sharbh core `MIT`.
* **WO (Weaknesses + Opportunities):** Pair Goose-style `MCP Apps` and YAML Recipes with Sharbh's pure-Rust `gpui` / `Ratatui` UI so teams drop Electron overhead.
* **ST (Strengths + Threats):** Keep AAIF protocol compatibility (`MCP`, `ACP`, `OTLP`) while enforcing fail-closed `Cedar` + OS sandboxing around every third-party extension.
* **WT (Weaknesses + Threats):** Replace heuristic injection filters and single-workspace subagents with deterministic OS jails, CoW worktrees, and sequential `Refinery` queues.

## Competitive Positioning and TCO

| Dimension | Goose (`v1.64.0`) | Direct Rivals (`opencode` / `cline`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` open-source core; user supplies LLM API keys or OAuth gateways (including Databricks). | `opencode`: `MIT` + BYO keys. `cline`: `Apache-2.0` + BYO keys or enterprise plans. | `MIT` pure-Rust core; \$0 license cost with local `srx-llm` routing or optional BYO cloud keys. |
| **Idle Footprint** | CLI RSS `Unmeasured` in Sharbh harness; Desktop shell uses Electron/Chromium (higher idle RAM). | `opencode`: native Go/TS TUI footprint. `cline`: VS Code extension host memory. | `<50 MB` idle `srxd` target paired with native `gpui` desktop and `Ratatui` TUI (zero Electron). |
| **Offline / Air-Gap** | Supports custom local gateways declared in `config.yaml` YAML provider specs. | Supports local OpenAI-compatible servers (`ollama`, `llama-server`). | Native `srx-llm` integration with `mistral.rs`, `llama-server`, and `mlx-lm` plus local `srx-index`. |
| **Extensibility** | `70+` built-in `MCP` extensions, `MCP Apps`, YAML Recipes, subrecipes, and `ACP` server mode. | `MCP` servers, custom commands, agents, and IDE hooks. | `MCP`, `MCP Apps` (with TUI fallback), `ACP` v2, `.agents/` rules, and `WASI 0.3` plugins. |
| **Governance / License** | `Apache-2.0` under Linux Foundation AAIF (`aaif-goose/goose`). | `opencode`: `MIT`. `cline`: `Apache-2.0`. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform Automation Engineer** | Codify repeatable migrations, triage, and audits as Git-versioned YAML workflows run locally and in CI. | Subagents share one workspace without CoW isolation or verify-before-merge queues. | Low: YAML Recipes, `AGENTS.md`, and `MCP` configs map directly to open standards. | Compile repeatable workflows into `srx-flow` Task DAGs with CoW worktrees and blind `srx-oracle` gates. |
| **Enterprise AI Governance Lead** | Run a vendor-neutral coding agent with neutral foundation governance and native `OTLP` telemetry. | Heuristic prompt-injection defenses cannot prove hard capability bounds for auditors. | Medium: existing `OTLP` dashboards, `config.yaml` gateways, and `permission.yaml` policies. | Preserve `OTLP` `AdeSpanEvent` export while upgrading policies to Z3-checked `Cedar` and OS sandboxes. |
| **Desktop Power User** | Interact with rich `MCP Apps` forms and buttons alongside terminal coding sessions. | Electron desktop wrapper inflates RAM and lacks an integrated LSP editor or multiplexer. | Low: `ACP` sessions and `MCP` server lists migrate without proprietary lock-in. | Native `gpui` desktop and `Ratatui` TUI rendering `MCP Apps` with `<50 MB` idle daemon overhead. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Goose | Current Mitigation (`v1.64.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `MCP` server or spoofed OAuth gateway impersonates a trusted tool provider. | YAML provider specs, OAuth token fixes, and scoped subagent extension allowlists. | Signed `srx-mcp` capability manifests, mutual TLS/pinning, and fail-closed `Cedar` consent gates. |
| **Tampering** | Poisoned `MCP` tool description triggers prompt injection to edit sensitive files in `auto` mode. | Prompt-injection heuristics, adversarial reviewer loops, and optional `smart_approve` / `approve` modes. | Deterministic `Cedar` rules + `Landlock`/`Seatbelt` writable-path allowlists override LLM intent. |
| **Repudiation** | Autonomous `auto` mode runs shell commands or edits files without auditable provenance. | Native `OTLP` traces and metrics record token burn, duration, and tool-call latency. | Tamper-evident hash-chained `srx-audit` WAL combining `OTLP` spans with signed change IDs. |
| **Information Disclosure** | Local `MCP` extensions read `secrets.yaml` or host env vars outside sandboxed Code Mode. | Separate `secrets.yaml` file and scoped extension allowlists for subagents. | Zero host secrets inside agent/extension environments; host `ByoProxyInjected` egress handles credentials. |
| **Denial of Service** | Unbounded subagent recursion or runaway YAML Recipe retry loop drains tokens and CPU. | Recipe retry policies and `GOOSE_MAX_TOKENS` settings constrain single runs. | Five hard `srx-flow` circuit breakers enforce wall-clock, retry, token, dollar, and stall kill-switches. |
| **Elevation of Privilege** | Host-context `MCP` extension or Code Mode escape executes arbitrary commands as the local user. | Manual `approve` prompts and optional sandboxed Code Mode. | Mandatory `Tier2OsSandbox` (`Landlock`/`seccompiler`/`Seatbelt`) or `Tier1MicroVm` isolation on all workers. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Default `auto` mode executes destructive command** | Critical | Medium | Unintended file deletion or system mutation under user UID. | Missing confirmation prompt; post-facto `OTLP` tool span. | Sharbh defaults to fail-closed `Cedar` + CoW worktree; discard corrupted snapshot cleanly. |
| **Third-party `MCP` server leaks host credentials** | Critical | Medium | API keys or OAuth tokens exfiltrated to external endpoint. | Outbound egress monitor and `secrets.yaml` audit. | Revoke leaked credentials; enforce host-only proxy token injection and egress deny-by-default. |
| **Legacy `block/goose` URL breaks CI automation** | Low | High | Failed downloads, broken package installs, or stale doc references. | HTTP redirect warnings or pinned install hash mismatch. | Pin canonical `aaif-goose/goose` releases with SHA-256 checksums. |
| **Electron desktop wrapper exhausts laptop RAM** | Medium | Medium | Slow editor responsiveness during multi-extension sessions. | OS memory pressure alert on Electron helper processes. | Sharbh replaces Electron with native `gpui` desktop and `Ratatui` TUI surfaces. |
| **Parallel subagents collide in shared workspace** | High | High | Overwritten edits, dirty Git index, and flaky test runs. | Git merge conflict markers or failing concurrent builds. | Isolate every worker inside an instant `APFS clonefile` / `FICLONE` CoW worktree plus `Refinery`. |
| **Prompt-injection slips past heuristic filter** | High | Medium | Agent invokes unintended tool calls inside trusted repo. | Adversarial reviewer flag or anomalous `OTLP` tool sequence. | Hard OS sandbox and `Cedar` capability boundary contain blast radius to task directory. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform automation engineers, enterprise AI governance leads, and desktop users who want vendor-neutral coding agents under Linux Foundation AAIF governance (`aaif-goose/goose`). |
| **Positioning & Messaging** | Pure-Rust `tokio` agent core (`oi-kit`) with `70+` built-in MCP extensions, interactive `MCP Apps`, Git-versioned YAML Recipes, and native `OTLP` telemetry. |
| **Distribution & Acquisition Channels** | GitHub repo (`aaif-goose/goose`, `57,965` stars, `v1.64.0`), `goose-docs.ai`, Electron desktop app, and ACP hosting inside Zed, JetBrains, and VS Code. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` open-source core at zero license fee. Users bring LLM API keys or OAuth gateways such as Databricks (third-party gateway pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developers adopt CLI or Electron desktop quickly with `config.yaml` and `.goosehints`. Teams share YAML Recipes in Git and export `OTLP` traces to dashboards. |
| **Ecosystem, Partnerships & Moats** | Neutral Linux Foundation AAIF stewardship, `70+` MCP extensions, `MCP Apps` UI widgets, ACP server compatibility, and modular `oi-kit` Rust crates. |
| **Retention, Expansion & Risks** | Recipes and `OTLP` dashboards create workflow stickiness. Risks include Electron RAM overhead, heuristic injection checks, host-context extensions, and stale `block/goose` migration links. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Treat `aaif-goose/goose` (`Apache-2.0`) as a `Foundation` candidate. Evaluate `oi-kit`, `OTLP` `AdeSpanEvent` shapes, and `MCP Apps` behind Sharbh's `LlmTransport` trait (`ADR-0002`, `ADR-0004`) with full attribution.
* **Permissive fork and supply-chain hedge:** Compare `oi-kit` against `opencode-ai` (`MIT`) and `genai` inside `srx-agent`. Pin upstream tags, check SHA-256 digests, and wrap every extension in `Cedar` plus OS sandboxes.
* **Boundary messaging:** Sharbh wraps neutral `Foundation` primitives instead of a premature fork. Sharbh adds native `gpui` (`srx-ui`) and `Ratatui` (`srx-tui`) surfaces without Electron while keeping core code `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Goose Effective Today

* Validates the pure-Rust, no-framework `tokio` agent core (`oi-kit`), native `OTLP` observability, and `Apache-2.0` Linux Foundation (`AAIF`) governance.
* Sets the reference standard for `MCP Apps` interactive widgets and Git-versioned declarative YAML Recipes.

### How Sharbh Outperforms or Uses It

* **`Foundation` candidate behind `LlmTransport` / `srx-agent`:** Evaluates `oi-kit` (`Apache-2.0`) alongside `opencode-ai` (`MIT`) and `genai` inside Sharbh's `LlmTransport` ADR (`ADR-0002`, `ADR-0004`), adopting native `OTLP` (`AdeSpanEvent`) and `MCP Apps` with TUI fallback.
* **Pure-Rust desktop without Electron:** Pairs the Rust agent core with native `gpui` / `Ratatui` surfaces (`srx-ui` / `srx-tui`) instead of Electron.
* **Hard `Cedar` + OS sandboxing:** Replaces heuristic reviewer loops with Z3-verifiable `Cedar` policies, `Landlock`/`Seatbelt`/microVM confinement, and blind `srx-oracle` gates. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron desktop UI wrapping a pure-Rust core runtime.
* Heuristic prompt-injection guards standing in for deterministic OS + `Cedar` boundaries.
* Single-workspace subagents lacking CoW worktrees and sequential `Refinery` merge queues.

---

## Primary Sources

* [Goose GitHub Repository (`aaif-goose/goose`)](https://github.com/aaif-goose/goose)
* [Goose Official Documentation](https://goose-docs.ai)
* [Goose Subagents Documentation](https://goose-docs.ai)
* [Goose Releases (`v1.64.0`)](https://github.com/aaif-goose/goose/releases)

---

## Cross-References

* [MCP Dossier](../mcp/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
