# Kodu AI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [kodu-ai/claude-coder](https://github.com/kodu-ai/claude-coder)
* **Access & License:** Open-source extension (**`MIT`** claimed in docs; GitHub SPDX reports **`NOASSERTION`** — stalled upstream since `2025-04-30`)
* **Language / Stack:** **TypeScript** / **VS Code extension host** runtime
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodu AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kodu-ai/claude-coder` | SPDX `NOASSERTION` | stars `5,184` | pushed `2025-04-30` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Runs strictly inside the VS Code extension host. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Depends on host VS Code desktop window. |
| **IDE** | Partial | Stalled TypeScript VS Code extension (`kodu-ai/claude-coder`, last push `2025-04-30`). |
| **Web** | None | No standalone hosted web IDE. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Extension debugging:** Troubleshoots via VS Code `Developer: Show Logs` output channels and `Developer: Reload Window`.
* **Stall causes:** Frequently hangs on HTTP `429` rate limits, oversized context payloads, or stale API/credit auth tokens.
* **Name disambiguation:** Separate from `ikamensh/kodo` (Python orchestrator), `Kodo-IDE/Kodo` (`.NET`, `GPL-3.0`), and `OpenKodo/openkodo`.

---

## Core Concepts & Technical Mechanisms

Kodu AI (`kodu-ai/claude-coder`) delivers an autonomous Claude-focused coding-agent loop inside the **VS Code extension host**, dormant since `2025-04-30` with ambiguous `NOASSERTION` SPDX metadata.

* **In-extension autonomous loop:** Drives multi-turn file editing, diff application, and shell commands via `VS Code` extension APIs rather than a standalone `CLI` daemon.
* **Anthropic Claude orientation:** Targets `Anthropic Claude` models (`BYOK` keys or Kodu-managed credits) inside sidebar `webview` panels.
* **Interactive approval prompts:** Surfaces tool-execution approvals and file diff reviews inside `VS Code` UI panels.
* **Workspace-trust gating:** Relies on VS Code's `Workspaces: Manage Workspace Trust` security boundary before enabling edits.
* **Early Open VSX distribution:** Published extension builds through `Open VSX` and `VS Code Marketplace` channels during the 2024–2025 wave.
* **No headless CLI or SSH daemon:** Requires a live `Electron` `VS Code` window; cannot run unattended on headless servers or `CI` nodes.
* **No Git worktree orchestration:** Mutates the active editor checkout directly without isolated parallel `CoW` worktrees.
* **Stalled maintenance since April 2025:** Last repository push dates to `2025-04-30` (>19 months dormant as of `2026-12-20`), leaving `429` retry stalls unfixed.
* **Ecosystem migration:** Users moved toward the official `Claude Code` VS Code extension or actively maintained open-source forks such as `Cline`.
* **Distinct from similarly named tools:** Completely unrelated to `ikamensh/kodo`, `Kodo-IDE/Kodo`, and `OpenKodo/openkodo`.

```mermaid
flowchart LR
    Dev["VS Code User"] --> Host["VS Code Extension Host (Electron / Node)"]
    Host --> Ext["kodu-ai/claude-coder (Stalled Apr 2025)"]
    Ext --> API["Anthropic Claude API / Credit Service"]
    Ext --> Editor["Active Checkout Buffers & Terminal"]
```

---

## Release Notes and Feature Evolution

* **2024–early 2025 wave:** Shipped sidebar Claude coding loop on VS Code Marketplace and Open VSX with BYO key and credit-service modes.
* **Stall point (`2025-04-30`):** Last recorded commit pushed to `kodu-ai/claude-coder`; `5,184` GitHub stars frozen without active updates.
* **Post-stall landscape (verified `2026-12-20`):** Missing modern Claude API releases, `MCP` updates, and dependency security fixes while users migrated to Cline or Claude Code.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Workspaces: Manage Workspace Trust` | Security | VS Code trust gate before edits | Committed-`HEAD` `.srx/` trust gate |
| Anthropic key / credits | Auth | Sidebar BYO key or Kodu credits | Multi-provider `srx-llm` + local weights |
| Tool approval panel | UI | Interactive diff/command confirmation | `Cedar` policy + inline review card |
| `Developer: Show Logs` | Debug | Extension output channel | Structured `srx-audit.db` + OTLP |
| `Developer: Reload Window` | Recovery | Manual Electron host restart | Persistent SQLite circuit breakers |

---

## Developer Workflow Analysis

1. **Install:** Developer installs the extension from Open VSX or VS Code Marketplace and grants workspace trust.
2. **Prompt loop:** User enters a task in the sidebar webview; the extension calls Claude and edits active checkout files directly.
3. **Failure recovery:** On HTTP `429` limits or oversized contexts, the sidebar stalls until the user reloads the VS Code window.
4. **Sharbh approach:** Runs `srx-agent` headlessly or with native UI over CoW worktrees, `ropey` + `tree-sitter` buffers, `srx-pty`, and `5` persistent SQLite circuit breakers.

---

## Empirical Metrics and Benchmarks

* **Adoption & stagnation baseline:** Holds `5,184` GitHub stars with zero pushes since **`2025-04-30`** (>19 months dormant as of December 2026).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, completion-latency, or SWE-bench scores (`Unmeasured` VS Code extension-host overhead).
* **SPDX clarity:** GitHub reports `NOASSERTION` (`0` Cargo-compatible Rust crates).

---

## Security Posture, CVEs, and User Pain Points

* **Stalled and aging repository (pain point):** Dormant since April 2025, missing modern Claude API features, `MCP` updates, and npm dependency security fixes.
* **Locked to Electron VS Code host:** Cannot operate headless over SSH, in terminal-only sessions, or across mobile/tablet surfaces.
* **Rate-limit & context-overload stalls:** Oversized repo reads and `429` retries hang sidebar sessions without persistent SQLite circuit breakers.
* **Direct checkout mutation risk:** Edits the user's primary working tree directly without CoW worktree isolation or atomic rollback checkpoints.
* **Ambiguous SPDX metadata:** `NOASSERTION` requires manual license review before referencing code.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple sidebar UX with visual diff approvals (`5,184` historical stars); early Open VSX distribution; VS Code workspace-trust integration. |
| **Weaknesses** | Dormant since `2025-04-30` (>19 months); ambiguous `NOASSERTION` SPDX; Electron VS Code lock-in; no headless CLI, worktree isolation, or circuit breakers. |
| **Opportunities** | Delivering faster headless + GUI pure-Rust agent loops with CoW worktrees and persistent SQLite circuit breakers in `srx-agent`. |
| **Threats** | Unpatched npm dependency vulnerabilities and broken upstream API calls as provider specs advance past April 2025. |

### Strategic Takeaways

* **SO:** Run `srx-agent` over native `ropey` + `tree-sitter` buffers and APFS/FICLONE CoW worktrees with zero Electron host tax.
* **WO:** Replace silent HTTP `429` hangs with `5` persistent SQLite circuit breakers and multi-provider routing via `srx-llm`.
* **ST:** Exclude dormant `NOASSERTION` repos from Sharbh's `MIT` Cargo graph and release archives.
* **WT:** Never mutate the user's primary working tree directly without atomic rollback isolation.

---

## Competitive Positioning and TCO

| Dimension | `Kodu AI` (Stalled) | `Cline` / Active Ext | `Sharbh` (`srx-agent`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `NOASSERTION` (claimed `MIT`) | Open-source extension | `MIT` core (`$0`) | Verified `MIT` |
| **Idle Footprint** | Electron VS Code host | Electron VS Code host | `<50 MB` local `srxd` | Zero Electron |
| **Offline / Air-Gap** | Cloud Claude / credits | BYOK / local endpoints | Full `AirgapLocal` default | Local-first |
| **Maintenance Status** | Dormant since `2025-04-30` | Actively maintained | First-party pure Rust | Active core |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **VS Code Solo Dev** | Run autonomous edits with diff approval. | Dormant extension stalls on `429`/context. | Low; swap extension or CLI. | Fast headless + GUI `srx-agent`. |
| **SSH / Headless User** | Execute agents on remote build servers. | Requires live Electron VS Code window. | High staying on host-locked ext. | Native pure-Rust `srxd` daemon. |
| **Compliance Lead** | Approve only clearly licensed tooling. | GitHub SPDX reports `NOASSERTION`. | Zero; excluded from Cargo graph. | Audited `MIT` workspace crates. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Name confusion with `kodo` / `Kodo-IDE`. | Manual repo URL checks. | Explicit disambiguation in registry. |
| **Tampering** | Direct edit corrupts primary checkout tree. | Manual approval dialogs. | Isolated CoW worktree per agent task. |
| **Repudiation** | Disputed shell command inside sidebar run. | Ephemeral output channel. | Signed `srx-audit.db` event timeline. |
| **Information Disclosure** | Full repo sent to cloud credit service. | User API key selection. | `srx-redact` + `AirgapLocal` default. |
| **Denial of Service** | `429` retry loop freezes VS Code sidebar. | Manual `Reload Window`. | `5` SQLite circuit breakers in `srxd`. |
| **Elevation of Privilege** | Approved command runs unrestricted on host. | VS Code workspace trust. | `srx-sandbox` + fail-closed `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **HTTP `429` / context stall** | Medium | High | Frozen sidebar session | Hanging spinner | `5` SQLite circuit breakers + provider fallback. |
| **Unpatched dormant npm dependency** | High | High | Extension-host compromise | Advisory scan | Exclude dormant `2025-04-30` repo. |
| **Direct working-tree corruption** | High | Medium | Lost uncommitted edits | `git status` diff | Mandatory CoW worktree isolation. |
| **Ambiguous license contamination** | Medium | Low | Compliance audit blocker | SPDX `NOASSERTION` | Keep strict clean-room `MIT` boundary. |
| **API schema drift breaks extension** | High | High | Tool calls fail permanently | Upstream HTTP `400` | Active `srx-llm` adapter maintenance. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual VS Code developers from the 2024–early 2025 wave who wanted an in-editor Claude coding agent with visual diff approvals. |
| **Positioning & Messaging** | Pitched zero-setup autonomous Claude file edits and command runs directly inside a VS Code sidebar webview via BYO keys or managed credits. |
| **Distribution & Acquisition Channels** | VS Code Marketplace, Open VSX, and GitHub (`kodu-ai/claude-coder`, `5,184` stars), stalled with zero repository pushes since `2025-04-30`. |
| **Pricing, Packaging & Monetization** | Claimed `MIT` extension (`NOASSERTION` GitHub SPDX) paired with optional Kodu-managed credit billing (`Undisclosed` exact rates) or BYO Anthropic keys. |
| **Sales Motion & Adoption Loop** | Marketplace install inside Electron VS Code, grant `Workspaces: Manage Workspace Trust`, paste Anthropic key or buy credits, and approve sidebar edits. |
| **Ecosystem, Partnerships & Moats** | Early Anthropic Claude sidebar UX built an initial star base (`5,184`), but lacked CoW worktrees, `MCP` updates, or headless daemon portability. |
| **Retention, Expansion & Risks** | Over 19 months dormant (`2025-04-30`), HTTP `429` stalls, unpatched npm packages, and direct checkout edits drove heavy churn toward `Claude Code` and `Cline`. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Remove abandoned-extension supply-chain risk (`2025-04-30` stall), ambiguous `NOASSERTION` SPDX licensing, and Electron VS Code lock-in in one pure-Rust binary.
* **Migration path to `MIT` pure-Rust crates:** Move stalled sidebar tasks onto `srx-agent`, `<50 MB` headless `srxd`, and `srx-llm` with `5` persistent SQLite circuit breakers. Run `srx-pty` and CoW worktrees across all surfaces (`ADR-0001` to `ADR-0008`, `FF-ORC-001`).
* **Auditability and governance counter-messaging:** Protect primary checkouts via atomic CoW worktree isolation, fail-closed `Cedar` + `srx-sandbox` confinement, `srx-redact` egress scrubbing, and signed `srx-audit.db` timelines under verified `MIT` licensing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Early accessible example of sidebar autonomous coding loops inside VS Code with visual diff approvals.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes stalled `kodu-ai/claude-coder` completely from its `MIT` workspace and Cargo graph (`ADR-0001`, `ADR-0006`).
* **Pure-Rust headless + GUI engine:** `srx-agent` executes directly over `ropey` + `tree-sitter` buffers, crash-isolated `srx-pty`, APFS/FICLONE CoW worktrees, and `srx-sandbox` confinement with zero VS Code dependency (`ADR-0002`, `ADR-0004`, `FF-ORC-001`).
* **Circuit-broken multi-provider loop:** Replaces silent extension hangs with `5` persistent SQLite circuit breakers and multi-provider routing via `srx-llm` (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Tying core agent execution to VS Code's Electron extension-host lifecycle.
* Depending on dormant extensions stalled since April 2025 with `NOASSERTION` SPDX metadata.
* Mutating primary checkouts directly without worktree isolation.

---

## Primary Sources

* [kodu-ai/claude-coder GitHub repository](https://github.com/kodu-ai/claude-coder)
* [Kodu extension on Open VSX](https://open-vsx.org)
* [Cline actively maintained alternative](https://github.com/cline/cline)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Kodo Dossier (`ikamensh/kodo`)](../kodo/README.md)
* [Kodo IDE Dossier (`Kodo-IDE/Kodo`)](../kodo-ide/README.md)
* [Design Directory Index](../README.md)
