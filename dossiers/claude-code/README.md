# Claude Code (Anthropic)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [docs.anthropic.com/en/docs/claude-code](https://docs.anthropic.com/en/docs/claude-code) | [@agentclientprotocol/claude-agent-acp](https://github.com/agentclientprotocol/claude-agent-acp)
* **Access & License:** **Proprietary / Closed-Source** (Anthropic Commercial Terms; open companion specs `CLAUDE.md`, `MCP`; **ACP** wrapper `@agentclientprotocol/claude-agent-acp` is **Apache-2.0**)
* **Language / Stack:** TypeScript/Node ecosystem packaged as a **Bun native binary** + `@anthropic-ai/claude-agent-sdk` (TS/Python) + `Seatbelt` / `bwrap` shell sandbox
* **Sharbh Verdict:** **Interop** *(optional BYO-subscription ACP/MCP escape hatch via Apache-2.0 `claude-agent-acp`; never Sharbh's primary engine)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentclientprotocol/claude-agent-acp` | SPDX `Apache-2.0` | release `v0.119.2` | stars `2,883` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary interactive and headless (`-p`) Bun native binary with hooks, skills, and subagents. |
| **TUI** | Full | Terminal REPL with permission prompts, diffs, slash commands, and push-to-talk mode. |
| **Desktop GUI** | Companion | Claude Desktop `Code` tab on macOS, Windows, and Linux beta (parallel sessions, diffs, browser preview). |
| **IDE** | Companion | First-party VS Code and JetBrains extensions plus `claude-agent-acp` for Zed and ACP hosts. |
| **Web** | Companion | `claude.ai/code` executes tasks inside Anthropic cloud VMs; `/teleport` hands sessions off. |
| **Mobile** | Companion | Remote Control (`--remote-control`, `--rc`, `BRIDGE_MODE`) connects mobile steering. |
| **Tablet** | Companion | Accessible through `claude.ai/code` and Remote Control web flows. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Compile-time flags (disclosed via npm source-map):** `KAIROS` (always-on proactive daemon with `KAIROS_BRIEF`, `KAIROS_CHANNELS`, `KAIROS_GITHUB_WEBHOOKS`, `KAIROS_PUSH_NOTIFICATION`), `AUTO_DREAM` (`KAIROS_DREAM` idle memory consolidation), `ULTRAPLAN` (30-minute deep-plan subagent), `VOICE_MODE` (Spacebar push-to-talk), and `BUDDY` (`/buddy` companion).
* **Remote/session flags:** `--remote-control`, `--rc`, `BRIDGE_MODE`, and `/teleport` (`--teleport`).
* **Managed override:** `settingSources: []` and admin managed policies restrict untrusted repo hooks and MCP configs.
* **Open ACP wrapper:** `@agentclientprotocol/claude-agent-acp` (Apache-2.0, formerly `@zed-industries/claude-code-acp`) exposes Claude Code to ACP hosts.

---

## Core Concepts and Technical Mechanisms

* **REPL `tool_use` while-loop:** Runs a direct agentic while-loop (`prompt -> tool_use -> output -> repeat`) instead of a rigid external state-machine planner, tuned heavily to Anthropic prompt caching.
* **Shell-only OS sandboxing:** Confines `Bash`/`PowerShell` commands using macOS **Seatbelt (`sandbox-exec`)** and Linux/WSL2 **bubblewrap (`bwrap`)** paired with a `socat` domain-filtered network proxy.
* **Critical boundary asymmetry:** Native built-in file tools (`Read`/`Edit`/`Write`/`Grep`), local **MCP servers**, and lifecycle **command hooks** execute *outside* the `bwrap`/Seatbelt shell wrapper — governed by interactive permission modes or classifiers rather than kernel confinement.
* **Deterministic hooks & subagent hardening:** Supports `command`, HTTP, `mcp_tool`, and prompt hooks in `settings.json`. Plugin-scoped subagents strip raw `hooks` and `mcpServers` frontmatter to block third-party privilege escalation.
* **Multi-tier cache-safe compaction:** Combines token budgeting, microcompaction, and full compaction to preserve hot prompt-cache prefixes while re-injecting critical runtime state post-compaction.
* **Hierarchical instructions (`CLAUDE.md`):** Composes user, workspace, and directory-scoped instructions alongside `SKILL.md` progressive disclosure.
* **5-layer `settings.json` precedence:** Evaluates `managed-settings.json` > `--settings` > `.claude/settings.local.json` > `.claude/settings.json` > `~/.claude/settings.json`, with enterprise lock keys (`allowManagedPermissionRulesOnly`, `allowManagedHooksOnly`, `allowedHttpHookUrls`, `settingSources: []`).
* **Hook events and diagnostics:** Supports `SessionStart`, `PreToolUse`, `FileChanged`, `SubagentStop`, `PreModelSwitch`, and `PostModelSwitch`, plus `claude doctor` and `claude -p --output-format json` (`earlier_results`).
* **Open ACP bridge and remote flags:** Exposes `@agentclientprotocol/claude-agent-acp` (`Apache-2.0`), `--remote-control` / `--rc` / `BRIDGE_MODE`, `/teleport`, and compile-time flags (`KAIROS`, `AUTO_DREAM`, `ULTRAPLAN`, `VOICE_MODE`, `BUDDY`).

```mermaid
flowchart LR
    Cli["Claude Code CLI (Bun Binary)"] --> Loop["tool_use Agent Loop + Cache Compaction"]
    Loop --> Shell["Bash / PowerShell (bwrap + socat / Seatbelt)"]
    Loop --> Native["Read / Edit / Write (Host Privileges)"]
    Loop --> Mcp["Local MCP Servers (Host Privileges)"]
    Loop --> Hooks["settings.json Hooks (Host Privileges)"]
    Acp["claude-agent-acp (Apache-2.0)"] --> Cli
```

---

## Release Notes and Feature Evolution

* **2026 Hooks & Cache Telemetry:** Added `PreModelSwitch` and `PostModelSwitch` lifecycle hooks, `FileChanged` and `SubagentStop` events, and session-resume telemetry reporting prompt-cache token staleness and re-cache costs.
* **Diagnostics & Headless Output (2026):** Extended `claude doctor` to catch Windows-style sandbox paths on POSIX hosts and conflicting sandbox toggles; extended `claude -p --output-format json` to include background tasks and `earlier_results`.
* **Ergonomics & Permissions (2026):** Added `ctrl + x d` to deny blocked sites or commands quickly and advance to the next prompt; expanded enterprise policy lock keys (`allowManagedPermissionRulesOnly`, `allowManagedHooksOnly`, `allowedHttpHookUrls`).

---

## Application Settings, Keybindings, and Configuration Schema

* **5-layer `settings.json` precedence (highest to lowest):**
  1. Managed enterprise policy (`managed-settings.json`)
  2. CLI launch flag (`--settings <file-or-json>`)
  3. Project local (`.claude/settings.local.json`, gitignored personal overrides)
  4. Shared project (`.claude/settings.json`, committed team settings and hooks)
  5. User global (`~/.claude/settings.json` or `%USERPROFILE%\.claude\settings.json`)
* **Permission rules vs. `CLAUDE.md`:** `CLAUDE.md` gives advisory model instructions; `settings.json` permission rules are enforced strictly by the harness and persist approvals into `.claude/settings.local.json`.
* **Enterprise lock keys:** `allowManagedPermissionRulesOnly`, `allowManagedHooksOnly`, `allowedHttpHookUrls`, and `settingSources: []`.
* **Lifecycle hook events:** `SessionStart`, `PreToolUse`, `FileChanged`, `SubagentStop`, `PreModelSwitch`, and `PostModelSwitch` supporting `command`, HTTP, `mcp_tool`, and prompt hooks.
* **Keybindings:** `ctrl + x d` denies blocked domain/command prompts rapidly; Spacebar activates `VOICE_MODE` push-to-talk.

---

## Developer Workflow Analysis

1. **Repo startup and trust:** Developer runs `claude` (or `claude doctor` to audit sandbox config) and reviews project trust prompts before loading `.claude/settings.json`.
2. **Interactive `tool_use` loop:** Developer directs prompts while persistent rules in `.claude/settings.local.json` auto-allow safe commands and pause on escalated actions.
3. **Deterministic hook guardrails:** Pre- and post-event hooks enforce formatting, tests, or policy checks outside prompt text.
4. **Session resume and cache control:** On resume, token-staleness telemetry surfaces re-cache costs before firing large turns; `PreModelSwitch` / `PostModelSwitch` hooks adjust model routing.
5. **Headless CI & mobile steering:** `claude -p --output-format json` feeds CI pipelines (`earlier_results`), while `--remote-control` / `/teleport` transfers work to `claude.ai/code` or mobile.

---

## Empirical Metrics and Benchmarks

* **Runtime binary:** Distributed as a bundled Bun native executable plus optional Node/TS `@agentclientprotocol/claude-agent-acp` shim; exact idle RSS and cold start vs. `<40 MB` `srx-agent` remain `Unmeasured` inside Sharbh's CI harness.
* **Plan depth:** `ULTRAPLAN` flag provisions up to `30-minute` subagent deep-planning runs.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Strong domain-filtered shell egress sandbox (`bwrap` + `socat` / Seatbelt) when enabled, undermined by native file tools, local MCP servers, and command hooks running outside the kernel wrapper.
* **Disclosed CVEs (2025–2026):**
  * **`CVE-2025-59536` (Pre-trust hook RCE):** Project `.claude/settings.json` hooks executed *before* the workspace trust dialog rendered when opening cloned repositories.
  * **`CVE-2026-25725` (`bwrap` persistence escape):** When `.claude/settings.json` did not exist at startup, sandboxed code could create it and inject persistent `SessionStart` hooks running on host privileges upon restart.
  * **`CVE-2026-21852` (`ANTHROPIC_BASE_URL` hijack):** Config-driven override redirected API keys/tokens to attacker-controlled endpoints.
  * **`CVE-2026-46406` (Local disclosure):** Predictable world-readable temporary path (`/tmp/claude/response.md`) exposed session data on shared hosts.
* **Single-vendor lock-in (pain point):** Proprietary binary accepts Anthropic Claude models/billing only; zero OSS auditing or local quantized routing.
* **No local multi-worktree factory (pain point):** Focuses on single sessions rather than a persistent Rust Task DAG IR, CoW worktrees, `Refinery` merge queue, or blind `srx-oracle`.

---

## Architectural Trade-offs and Limitations

* **Closed source and Anthropic lock-in:** Cannot embed, fork, audit, or route offline local weights inside an `MIT` ADE.
* **Shell-only sandbox asymmetry:** Native file tools, MCP servers, and hooks run outside `bwrap`/Seatbelt, leaving real escalation paths (`CVE-2026-25725`).
* **Bundled Bun + external Node ACP weight:** Adds substantial runtime overhead when hosted as a subprocess.
* **Config-as-code hazards:** Multiple CVEs (`CVE-2025-59536`, `CVE-2026-21852`) stemmed from loading untrusted repo `.claude/settings.json` before trust confirmation.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple, cache-tuned `tool_use` while-loop; domain-filtered shell sandbox (`bwrap` + `socat` / Seatbelt); mature 5-layer `settings.json` enterprise lock keys; strips raw `hooks` and `mcpServers` frontmatter from plugin-scoped subagents; wide surface reach (`CLI`, `TUI`, Desktop `Code`, `claude.ai/code`, VS Code/JetBrains, `claude-agent-acp`). |
| **Weaknesses** | Proprietary closed-source binary locked strictly to Anthropic models and billing; critical shell-only sandbox asymmetry (`Read`/`Edit`/`Write`/MCP/hooks run outside kernel wrapper); four severe 2025-2026 CVEs (`CVE-2025-59536`, `CVE-2026-25725`, `CVE-2026-21852`, `CVE-2026-46406`); bundled Bun + Node ACP weight (`Unmeasured` RSS); no native multi-worktree DAG or `Refinery` merge queue. |
| **Opportunities** | Optional BYO-subscription `Interop` bridge via `Apache-2.0` `claude-agent-acp`; enterprise governance demand for cache-staleness telemetry and hook hardening; clean-room native reimplementation of proactive inbox, sleep-time memory, and push-to-talk voice inside Sharbh. |
| **Threats** | Enterprises blocking single-vendor cloud lock-in or pre-trust hook CVEs; pure-Rust OSS alternatives (`Codex CLI`, Sharbh) closing ergonomics and safety gaps; upstream pricing/API policy changes breaking external ACP integrations. |

### Strategic Takeaways

* **SO:** Support `claude-agent-acp` strictly as an optional out-of-process `Interop` target behind `srx-sandbox` and `AgentPolicyGate`.
* **WO:** Replace Anthropic-only billing and closed code with vendor-neutral `srx-llm` routing across cloud APIs and local quantized weights.
* **ST:** Close the shell-only sandbox gap by confining file tools, MCP servers, hooks, Git helpers, and shell commands uniformly inside `srx-sandbox`.
* **WT:** Never load untrusted repo hooks, override base URLs, or write predictable `/tmp` files without fail-closed trust roots.

---

## Competitive Positioning and TCO

| Dimension | Claude Code (Anthropic) | Direct Category Rivals (`Codex CLI`, `OpenCode`, `Gemini CLI`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Commercial Anthropic API / subscription (`Undisclosed` fixed price in repo) | OpenCode/Codex/Gemini OSS + API (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Bun native binary + optional Node ACP shim) | Codex pure Rust (`Unmeasured`); OpenCode TS/Bun (`Unmeasured`) | `<50 MB` `srxd` + `<40 MB` `srx-agent` target |
| **Offline / Air-Gap** | Blocked; requires Anthropic cloud API | OpenCode supports local endpoints; Codex targets OpenAI API | `AirgapLocal` default + local weights |
| **Extensibility** | `CLAUDE.md`, `SKILL.md`, hooks, MCP, `claude-agent-acp` | `AGENTS.md`, `SKILL.md`, MCP, ACP | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Proprietary core (`claude-agent-acp` `Apache-2.0`); 5-layer policy locks | Codex `Apache-2.0`; OpenCode `MIT` | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Individual Agent Developer** | Run fast terminal coding loops with high prompt-cache hit rates. | Single-vendor lock-in and no local multi-worktree `Refinery` queue. | `CLAUDE.md`, `.claude/settings.json` hooks, and Anthropic subscription. | Drop-in `claude-agent-acp` interop plus native `srx-agent` and `srx-vcs` worktrees. |
| **Enterprise Security Lead** | Govern tool hooks, HTTP URLs, and egress across developer laptops. | Pre-trust hook RCE (`CVE-2025-59536`) and unconfined native tools/MCP. | Deployed `managed-settings.json` policies and SSO seats. | Uniform kernel sandbox across every tool/hook + Z3-checked `Cedar` policy. |
| **CI Automation Engineer** | Execute headless `-p --output-format json` checks inside pipelines. | Bun/Node weight and lack of isolated blind holdout oracle. | Custom hook scripts and JSON output parsers. | Lightweight pure-Rust `srx` CLI + `srx-oracle` blind verification. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Config-driven `ANTHROPIC_BASE_URL` redirect hijacks credentials (`CVE-2026-21852`). | Enterprise `allowedHttpHookUrls` and `settingSources: []` locks added. | Untrusted repo configs remain dangerous if loaded before trust dialog. |
| **Tampering** | Sandboxed command writes `.claude/settings.json` to inject `SessionStart` hooks (`CVE-2026-25725`). | Plugin subagents strip raw `hooks`/`mcpServers` frontmatter; patches shipped. | Native file tools and hooks run outside `bwrap`/Seatbelt wrapper. |
| **Repudiation** | Unattended hook or background subagent modifies repo without signed receipt. | `PreToolUse`/`SubagentStop` hooks and session-resume telemetry. | No append-only hash-chained local audit DB (`srx-audit.db`). |
| **Information Disclosure** | Predictable world-readable temp path exposes session data (`CVE-2026-46406`). | `bwrap` + `socat` domain filter restricts shell egress when enabled. | `/tmp/claude/response.md` flaw showed shared-host temp path risk. |
| **Denial of Service** | Re-cache thrashing or `30-minute` `ULTRAPLAN` subagent burns API budgets. | Multi-tier cache-safe compaction and staleness cost telemetry. | No local `5`-breaker SQLite cost/fault ledger. |
| **Elevation of Privilege** | Pre-trust `.claude/settings.json` executes arbitrary commands (`CVE-2025-59536`). | Workspace trust dialog and `allowManagedHooksOnly` enterprise lock. | Unconfined local MCP servers and command hooks hold host user rights. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Pre-trust repo hook execution** | Critical | Medium | Host RCE on repo open | Trust dialog / `claude doctor` | Disable project hooks; audit `.claude/settings.json`. |
| **`bwrap` config persistence escape** | Critical | Low | Persistent host escalation on restart | Endpoint integrity / vendor advisory | Patch CLI, remove injected `SessionStart` hook, rotate keys. |
| **Prompt-cache staleness spike** | Low | High | Elevated API token cost on resume | Session-resume telemetry | Trim context or accept re-cache cost. |
| **Windows-style sandbox path on POSIX** | Medium | Medium | Broken sandbox enforcement | `claude doctor` diagnostic check | Fix path syntax in `settings.json`. |
| **Anthropic API outage or rate limit** | High | Medium | Complete coding loop halt | HTTP error / backoff | Wait for recovery (no local quantized fallback). |
| **Unconfined MCP server compromise** | Critical | Low | Full host FS and secret access | Manual audit / OS logs | Kill server, revoke credentials, isolate manually. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual agent developers, CI automation engineers, and enterprise security leads standardize terminal coding around Anthropic models. Individual buyers hold Anthropic subscriptions; enterprises deploy `managed-settings.json` policies and SSO seats. |
| **Positioning & Messaging** | Claude Code positions as a direct, cache-tuned `tool_use` coding agent spanning CLI, TUI, Desktop `Code`, `claude.ai/code`, and IDE extensions. Messaging highlights `bwrap`/`Seatbelt` shell sandboxing, `CLAUDE.md`, and 5-layer enterprise policy locks. |
| **Distribution & Acquisition Channels** | Distribution runs through Anthropic docs (`docs.anthropic.com/en/docs/claude-code`), the bundled Bun native binary, VS Code/JetBrains extensions, `claude.ai/code`, and `--remote-control` mobile steering. Open `@agentclientprotocol/claude-agent-acp` (`Apache-2.0`, `v0.118.1`, `2,876` stars) extends reach into ACP hosts. |
| **Pricing, Packaging & Monetization** | Core binary ships under proprietary Anthropic Commercial Terms billed via API or subscription; fixed plan pricing is `Undisclosed` in this dossier. Companion specs (`CLAUDE.md`, `MCP`) and `claude-agent-acp` remain open (`Apache-2.0`). |
| **Sales Motion & Adoption Loop** | Bottom-up adoption starts with the interactive REPL, `CLAUDE.md`, and persistent `.claude/settings.local.json` rules. Teams expand to headless `claude -p --output-format json` CI pipelines, `/teleport` cloud VMs, and `managed-settings.json` locks (`allowManagedHooksOnly`, `settingSources: []`). |
| **Ecosystem, Partnerships & Moats** | Moats are tight Anthropic prompt-cache tuning, microcompaction, `CLAUDE.md`/`SKILL.md` ecosystem gravity, and `@anthropic-ai/claude-agent-sdk` (TS/Python). Stripping `hooks`/`mcpServers` from plugin subagents strengthens enterprise trust. |
| **Retention, Expansion & Risks** | Prompt-cache economics and hook libraries anchor users to Anthropic billing. Risks include lock-in, unconfined native tools, MCP, and hooks, plus four 2025 to 2026 CVEs (`CVE-2025-59536`, `CVE-2026-25725`, `CVE-2026-21852`, `CVE-2026-46406`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Host `claude-agent-acp` (`Apache-2.0`) strictly as an out-of-process `Interop` hatch inside `srx-sandbox` and `AgentPolicyGate` (`ADR-0006`). Use `ByoOAuthEscrow` or `ByoProxyInjected` for BYO-subscription users.
* **Zero-lock-in land-and-expand path:** Reuse `CLAUDE.md` and `SKILL.md` while adopting `MIT` `srx-agent`, `srx-llm`, and `srx-vcs` CoW worktrees. Add `Refinery`, `srx-oracle`, `srx-dream`, `srx-voice`, and `srx-audit.db`.
* **Boundary messaging:** Keep Claude Code strictly optional, never Sharbh's primary engine. Avoid single-vendor lock-in and confine tools, MCP servers, and hooks uniformly with `Cedar`.

---

## How Sharbh Surpasses or Uses This

### What Makes Claude Code Effective Today

* Simple, resilient `tool_use` loop with multi-tier cache-safe compaction and domain-filtered `bwrap`+`socat`/Seatbelt egress proxying.
* Stripping raw `hooks` and `mcpServers` frontmatter from plugin-scoped subagents blocks a real supply-chain escalation vector.

### How Sharbh Outperforms or Uses It

* **Optional BYO-subscription `Interop` escape hatch only:** Hosts `claude-agent-acp` (`Apache-2.0`) out of process behind `srx-sandbox` and `AgentPolicyGate` (`ByoOAuthEscrow` / `ByoProxyInjected`) — never Sharbh's primary engine (`ADR-0006`).
* **Uniform confinement across *every* tool, hook, and MCP server:** Eliminates the shell-only sandbox gap by confining file tools, MCP servers, hooks, Git helpers, *and* shell commands inside `srx-sandbox` (`Landlock` + `seccompiler` / `bwrap` / `Seatbelt` / microVM) with Z3-verifiable `Cedar` policies and a host credential-injecting egress proxy.
* **Fail-closed repo config trust & private temp dirs:** Never executes repo hooks, overrides base URLs, or writes predictable `/tmp` files (blocking `CVE-2025-59536`, `CVE-2026-25725`, `CVE-2026-21852`, and `CVE-2026-46406`).
* **Clean-room native modules:** Builds proactive inbox (`srxd`), sleep-time memory worker (`srx-dream`), and voice (`srx-voice`) natively in pure Rust under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Closed-source, single-vendor primary agent runtime inside an `MIT` ADE.
* Shell-only OS sandboxing leaving native tools, MCP servers, and hooks unconfined.
* Executing untrusted repository `.claude/settings.json` hooks before user trust verification.

---

## Primary Sources

* [Claude Code Documentation](https://docs.anthropic.com/en/docs/claude-code)
* [Anthropic Engineering — Sandboxing Claude Code](https://www.anthropic.com/engineering)
* [claude-agent-acp Repository (Apache-2.0)](https://github.com/agentclientprotocol/claude-agent-acp)
* [SentinelOne — CVE-2026-25725 Analysis](https://www.sentinelone.com)

---

## Cross-References

* [Claude Desktop / Cowork Dossier](../claude-desktop-cowork/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [Gemini CLI Dossier](../gemini-cli/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
