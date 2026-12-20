# Google Antigravity

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [antigravity.google](https://antigravity.google) (Google; IDE, 2.0 desktop app, `agy` CLI, and Python SDK)
* **Access & License:** **Proprietary / Closed-Source** (Google AI plans: Individual `$0`, Pro `$19.99/mo`, Ultra `$99.99–$199.99/mo`, Enterprise `~$30+/seat`)
* **Language / Stack:** VS Code-derived standalone IDE + desktop control center (macOS, Windows, Linux) + `agy` CLI (`agy acp` server) + Python SDK; Gemini 4 + optional Claude 5.5
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active (v2.0 ecosystem)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `agy` CLI for interactive shells, headless CI, SSH sessions, and `agy acp` server. |
| **TUI** | Partial | Terminal interaction through `agy` CLI. |
| **Desktop GUI** | Native (Electron/Webview) | Antigravity 2.0 control center (macOS, Windows, Linux) for parallel agents, diffs, and workspaces. |
| **IDE** | Full | Standalone VS Code-derived IDE plus extensions for VS Code, Visual Studio, JetBrains, Android Studio, Xcode, and Zed. |
| **Web** | Partial | Remote agents and cloud integrations; core workspace runs locally or across extensions. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Embedded ACP server (`agy acp`):** Lets third-party ACP hosts (such as Zed) spawn and steer the Antigravity agent directly inside native panels.
* **Built-in slash commands:** Exposes `/swarm` for parallel background agent teams, `/btw` for non-disruptive side queries, and `/compact` for context management.
* **Extension marketplace:** Supports plugins, custom agents, and MCP connectors alongside a Python SDK for programmatic workflows and evaluations.

---

## Core Concepts and Technical Mechanisms

* **Multi-surface unified agent engine:** Shares one synchronized agent core across the standalone IDE, Antigravity 2.0 desktop control center, `agy` CLI, IDE extensions, and Python SDK — letting developers switch surfaces without losing workspace state.
* **Parallel agents and `/swarm`:** Runs multiple background agents concurrently across components or branches, pairing autonomous coding with live diff inspection inside mission-control views.
* **Autonomous browser and verification loop:** Spins up local dev servers (`localhost`), interacts with virtual displays/browsers, browses docs, and runs tests to self-verify patches.
* **Artifact and context discipline:** Structures outputs as inspectable artifacts with rule/skill config layers and `/compact` context trimming to keep long sessions coherent.
* **Cross-vendor paid model access:** Optimizes primarily for Google Gemini 4 models while exposing optional frontier alternatives (such as Claude 5.5) on paid tiers.
* **Open protocol bridge (`agy acp` + `MCP`):** Connects outward to third-party editors via ACP and external tools/data via MCP.

```mermaid
flowchart LR
    Surfaces["IDE / 2.0 App / agy CLI / Extensions"] --> Engine["Antigravity Agent Engine"]
    Engine --> Swarm["Parallel /swarm Subagents"]
    Engine --> Browser["Integrated Browser + Test Loop"]
    Engine --> Acp["agy acp Server (Zed / External Hosts)"]
    Engine --> Mcp["MCP Plugins + Marketplace"]
    Engine --> Cloud["Google AI Quotas (Gemini 4 / Claude 5.5)"]
```

---

## Release Notes and Feature Evolution

* **Antigravity `2.0` (2026):** Decoupled agents from IDE-only plugins into a standalone desktop app centered on conversations, artifacts, and multi-folder workspaces across macOS, Windows, and Linux.
* **December 2026 Refinements:** Shipped sectioned Settings (`Preferences`, `Agent`, `System`) with **Settings Search**, **local conversation forking** (same directory or isolated Git worktree), personal Gemini API keys with manual plan/quota refresh, **Add to Chat** browser element picking, tab mute toggles, trackpad pinch-zoom on screenshots, and password-manager vault domain auto-blocks.
* **MCP Apps & Automations:** Added interactive rich-UI **MCP Apps** (live logs, metrics, charts in sidebars/tabs) and cron-style `/schedule` background tasks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Settings layout:** Organized into `Preferences`, `Agent`, and `System` panes with built-in **Settings Search** plus *Software Engineering* vs. *Knowledge Work* mode toggle.
* **Permission presets (`Agent Settings`):**
  * `Request Review` (default): runs safe sandboxed terminal commands automatically; prompts for external writes or risky actions.
  * `Auto (Preview)`: evaluates commands and edits dynamically to pass safe reversible actions.
  * `Turbo`: unrestricted execution mode.
* **Customization hierarchy:** `.agents/` (`rules`, `skills/*/SKILL.md`, `hooks.json`) supporting `SessionStart`, `PreToolUse`, and `PostToolUse` JSON hooks.
* **Plugin & MCP management:** Managed under `Plugins -> Installed -> MCP Servers`.
* **Enterprise guardrails:** Admin URL allowlists, remote control limits, and automatic protection against agent interaction with sensitive password-manager vault domains.
* **Slash commands:** `/swarm`, `/btw`, `/compact`, and `/schedule`.

---

## Developer Workflow Analysis

1. **Dynamic orchestrator planning:** Reasoning planner model (`Gemini 4 Carbon`) writes an inspectable plan artifact before handing execution to a faster model (`Gemini 4 Hydrogen`).
2. **Parallel subagent delegation:** Primary orchestrator spawns focused subagents (`/swarm`, research, browser) to keep the main context window clean.
3. **Browser playtesting & visual verification:** Built-in `browser` subagent opens local apps, captures screenshots, inspects network calls, and supports **Add to Chat** context selection.
4. **Branching & experimentation:** Developer forks active or completed conversations at any turn into the same folder or an isolated Git worktree.
5. **Recurring automation:** Developer schedules repeatable checks via `/schedule` and inspects rich **MCP Apps** panels inline.

---

## Empirical Metrics and Benchmarks

* **Quota window model:** Pro (`$19.99/mo`) refreshes dynamic rate-limit pools every `5 hours`; Ultra tiers (`$99.99/mo` and `$199.99/mo`) scale rate allowances `5x` and `20x` over Pro.
* **Exact token caps and RSS:** Google publishes zero hard numerical token caps; exact idle RSS and startup timings are `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Closed proprietary runtime tied to Google cloud accounts and dynamic server-side rate limits. Offers marketplace MCP connectors and local browser/shell execution without publicly auditable `Cedar` policies or open-source sandbox verification.
* **CVEs and advisories:** No standalone public CVE assigned directly in NVD summaries as of `2026-12-20`; inherits standard closed-source auditability limits and upstream VS Code/Electron patch cadence.
* **Opaque quota pools (pain point):** Absence of published hard token caps prevents predictable budgeting before hitting sudden throttling walls.
* **Custom agent quota penalty (pain point):** Community measurements show custom/specialized subagent definitions burn dynamic rate-limit pools significantly faster than the default agent due to multi-step reasoning overhead.
* **Workspace account friction (pain point):** Consumer Pro/Ultra tiers require personal Google accounts rather than standard Google Workspace business accounts unless admins provision enterprise seats explicitly.

---

## Architectural Trade-offs and Limitations

* **Closed-source platform lock-in:** Zero auditable core crates, proprietary control plane, and account-bound quotas prevent offline `AirgapLocal` self-hosting.
* **Opaque billing dynamics:** Dynamic 5-hour quota pools obscure exact cost-per-task and penalize custom agent experiments unpredictably.
* **Heavy multi-surface JS/Electron footprint:** Standalone VS Code-derived IDE carries far higher idle RAM than a native pure-Rust kernel.
* **Enterprise account split:** Friction between personal Google accounts and Workspace/Cloud IAM policies complicates team adoption.

---

## How Sharbh Surpasses or Uses This

### What Makes Google Antigravity Effective Today

* Sets a high bar for multi-surface cohesion (standalone IDE, desktop mission control, `agy` CLI, `agy acp`, Python SDK, and broad IDE extensions).
* Validates `/swarm` parallel execution, `/btw` side queries, artifact-oriented review, and integrated browser self-verification.

### How Sharbh Outperforms or Uses It

* **Open `MIT` pure-Rust multi-surface stack (`srxd` + `srx-ui` + `srx-tui` + `srx-web` + `srx-mobile`):** Matches multi-surface unity across Desktop, TUI, Web, Mobile, Tablet, and TV with `<50 MB` idle RSS and zero proprietary cloud quotas (`ADR-0001`, `ADR-0002`).
* **Transparent local cost governance:** Replaces opaque 5-hour quota pools with exact per-task token/dollar accounting, five hard circuit breakers, and offline local inference routing (`srx-llm`).
* **Auditable `Cedar` + `srx-oracle` verification:** Replaces closed browser/shell loops with OS-enforced `srx-sandbox`, Z3-verifiable `Cedar` rules, and isolated blind-holdout `srx-oracle` tests.
* **Optional `ACP` coexistence:** Users with existing subscriptions can interoperate via `agy acp` behind `AgentPolicyGate` without tying Sharbh core to Google accounts. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Opaque dynamic quota pools with unpublished token limits and custom-agent multipliers.
* Mandatory personal or Google Cloud account authentication for core local workflows.
* Closed-source Electron IDE stack blocking independent security audits.

---

## Primary Sources

* [Google Antigravity Official Site](https://antigravity.google)
* [Google Antigravity Documentation](https://antigravity.google/docs)
* [Google Antigravity — Wikipedia](https://en.wikipedia.org/wiki/Google_Antigravity)
* [Antigravity Pricing and Quotas Analysis](https://developersdigest.tech)

---

## Cross-References

* [Gemini CLI Dossier](../gemini-cli/README.md)
* [Cursor Dossier](../cursor/README.md)
* [Kiro Dossier](../kiro/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
