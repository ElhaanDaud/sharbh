# JetBrains Air

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [jetbrains.com/air](https://www.jetbrains.com/air/) (JetBrains)
* **Access & License:** **Proprietary / Closed-Source** (bundled with JetBrains 2026.3 IDEs; supports BYO API keys, ACP agents, and free `Junie Lite` tier)
* **Language / Stack:** JVM / Kotlin (IntelliJ Platform), native mobile companion (iOS and Android), MCP client, and ACP agent host
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | release `2026.3` | status `Active` | verified `2026-12-20` (`web-search`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Auto-detects local CLI agents (`Claude Code`, `Codex`, `Gemini`, `OpenCode`) via ACP. |
| **TUI** | None | Relies on embedded IDE or external agent terminals. |
| **Desktop GUI** | Companion | Hosted inside IntelliJ Platform desktop IDEs across macOS, Linux, and Windows. |
| **IDE** | Full | Primary unified multi-agent hub shipped in JetBrains `2026.3`. |
| **Web** | Companion | Browser dashboard for tracking cloud tasks. |
| **Mobile** | Companion | Native iOS and Android Air app with E2E encrypted remote control and Cloud tab. |
| **Tablet** | Companion | Mobile companion scales across tablet viewports. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auto-detection:** Scans `PATH` for local coding CLIs and registers 1-click ACP agent connectors.
* **Free built-in fallback:** Ships `Junie Lite` for zero-configuration agent tasks without a JetBrains AI subscription.

---

## Core Concepts and Technical Mechanisms

* **Unified ACP agent hub:** Connects `Claude Code`, `Codex`, `Gemini`, `GitHub Copilot`, `OpenCode`, `Junie`, and any `ACP`-compatible agent inside one panel.
* **Parallel Git worktree workspaces:** Runs concurrent sessions on separate worktrees so parallel tasks do not collide on one working tree.
* **Line-anchored diff feedback:** Lets reviewers attach notes to specific diff lines and return precise context to active agents.
* **IDE semantic tools over MCP:** Exposes semantic search, debugger, and database tools directly to connected agents via `MCP`.
* **Dual `Remote` and `Cloud` mobile tabs:** Pairs E2E encrypted remote steering of desktop sessions (`Remote`) with laptop-closed cloud execution (`Cloud`).
* **Eco Modes:** Adds token-saving model profiles to cut credit burn on routine steps.
* **Local CLI auto-detection:** Scans `PATH` automatically to register 1-click `ACP` connectors for `Claude Code`, `Codex`, `Gemini`, and `OpenCode`.
* **Zero-config `Junie Lite` fallback:** Bundles a free built-in tier so developers start agent tasks without a JetBrains AI subscription.
* **Remote mobile controls (`iOS`/`Android`):** Exposes `Queue` vs. `Send now` follow-up behavior, `Soft-wraps`, `Show line numbers`, and theme toggles (`System default`, `Light`, `Dark`).
* **One-switch `Agent Hosts` disconnect:** Provides a master toggle to detach mobile clients from desktop IDE hosts, hiding the `Remote` tab and muting notifications cleanly.
* **BYO provider flexibility:** Accepts custom base URLs, external API keys, and existing CLI subscriptions alongside personal/org credit dashboards.

```mermaid
flowchart LR
    Ide["JetBrains IDE 2026.3"] --> Air["JetBrains Air Hub"]
    Air --> Acp["ACP Agents (Claude, Codex, Gemini, Junie)"]
    Air --> Wt["Parallel Git Worktrees"]
    Air --> Mcp["IDE MCP Tools (Search, Debug, DB)"]
    Air --> Diff["Line-Anchored Diff Review"]
    Mobile["Air Mobile (iOS / Android)"] -->|"E2E Remote"| Air
    Mobile -->|"Cloud Tab"| Cloud["JetBrains Cloud Runner"]
```

---

## Release Notes and Feature Evolution

* **`2026.3` (2026):** Introduced JetBrains Air natively across the JetBrains IDE lineup as a unified multi-agent hub with 1-click local CLI auto-detection, BYO API keys and custom base URLs, `Junie Lite` zero-config tier, line-anchored diff notes, Eco Modes, and parallel Git worktree sessions.
* **Air Mobile Companion (`iOS` / `Android`, 2026):** Shipped E2E encrypted remote approvals, command confirmations, follow-up queuing, and direct mobile-to-desktop cloud task hand-off.

---

## Application Settings, Keybindings, and Configuration Schema

* **Account and Organization:** Switches between personal and organization workspaces and displays AI credit usage.
* **App Behavior and Appearance:** Selects `System default`, `Light`, or `Dark` color themes per device.
* **Follow-up Behavior (Mobile):** Sets Send button action while an agent runs to either `Queue` (runs after current step) or `Send now` (interrupts immediately).
* **Display and Readability:** Toggles `Soft-wraps` for narrow-screen diffs and `Show line numbers`.
* **Agent Hosts (Remote Control):** Master toggle to connect or disconnect the mobile app from desktop IDE hosts; disabling hides the `Remote` tab and mutes local IDE notifications.
* **Provider Configuration:** Accepts BYO API keys, custom base URLs, and existing external agent subscriptions without mandatory JetBrains AI billing.

---

## Developer Workflow Analysis

1. **Multi-agent onboarding:** Developer opens a JetBrains `2026.3` IDE; Air auto-detects installed CLIs (`Claude Code`, `Codex`, `OpenCode`) and connects them in one click.
2. **Parallel dispatch:** Developer launches separate tasks across isolated Git worktrees while agents query IDE semantic search and debugger tools over `MCP`.
3. **Inline review loop:** Developer inspects central workspace diffs, anchors comments to specific lines, and returns targeted feedback.
4. **Away-from-desk steering:** Developer approves commands or switches between `Queue` and `Send now` follow-ups from the Air mobile app.
5. **Cloud hand-off:** Developer starts a task on the phone `Cloud` tab during commute and opens the completed branch inside the desktop IDE.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** Exact idle RSS and cold-start metrics are `Unmeasured` inside Sharbh's harness (JVM IntelliJ Platform footprint typically exceeds 1 GiB vs. `<50 MB` `srxd`).
* **Token savings (`Eco Modes`):** Vendor-cited savings percentage is `Undisclosed` as a reproducible benchmark.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Delegates execution to connected external ACP agents and IDE MCP tools; host confinement depends on each external CLI rather than one uniform OS sandbox.
* **CVEs and advisories:** No Air-specific CVEs disclosed in public advisories inspected as of `2026-12-20`.
* **User pain points:** Ties multi-agent orchestration to a heavy JVM desktop IDE and routes `Cloud` tasks through JetBrains cloud accounts.

---

## Architectural Trade-offs and Limitations

* **Heavy JVM baseline:** Requires IntelliJ Platform desktop memory even when users want fast terminal or headless orchestration.
* **Proprietary control plane:** Air hub, Eco Modes, and cloud hand-off cannot be audited or embedded inside an `MIT` ADE.
* **Fragmented confinement:** External CLI agents bring inconsistent OS sandbox policies.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Native unified multi-agent hub inside JetBrains `2026.3` with 1-click `ACP` auto-detection. | Heavy JVM / IntelliJ Platform baseline (`>1 GiB` typical footprint vs. `<50 MB` `srxd`). |
| Supports BYO API keys, custom base URLs, external subscriptions, and free `Junie Lite` fallback. | Proprietary closed-source hub, `Eco Modes`, and cloud hand-off block independent auditing. |
| Line-anchored diff feedback, parallel Git worktrees, and IDE semantic `MCP` tools (search, debug, DB). | Delegates sandboxing to each external CLI — inconsistent OS confinement across agents. |
| Polished `iOS`/`Android` companion with E2E `Remote`, `Cloud` tab, `Queue`/`Send now`, and kill switch. | Routes background `Cloud` tasks through JetBrains cloud accounts; token savings `Undisclosed`. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate line-anchored diff notes, `Queue`/`Send now`, and `Agent Hosts` kill switch in `MIT` `srx-ui`/`srx-mobile`. | JVM memory overhead slows multi-repo orchestration and competes with local LLMs/builds. |
| Enforce uniform `srx-sandbox` + `Cedar` confinement across every connected `ACP` agent and `MCP` tool. | Cloud account requirements deter air-gapped and zero-SaaS enterprise teams. |
| Replace proprietary cloud hand-off with self-hosted E2E `QUIC`/`MLS` (`srx-relay` + `iroh`). | Heterogeneous external CLI sandboxes create uneven blast-radius exposure on developer laptops. |
| Keep BYO-key and existing-subscription openness without tying headless orchestration to a full IDE. | Native lightweight Rust orchestrators (`orca`, Sharbh) undercut JVM desktop startup speed. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt Air's best UX patterns (`Queue`/`Send now`, line-anchored diff notes, `Agent Hosts` disconnect) inside pure-Rust `srx-ui` and `srx-mobile`.
* **WO (Weaknesses + Opportunities):** Drop mandatory JVM IDE weight and vendor cloud accounts via `<50 MB` `srxd`, CoW worktrees, and self-hosted `srx-relay`.
* **ST (Strengths + Threats):** Keep BYO-key and `ACP` flexibility while enforcing one uniform `Cedar` + `Tier2OsSandbox` wall across every CLI.
* **WT (Weaknesses + Threats):** Never trust closed cloud runners or heterogeneous per-CLI sandboxes for sensitive enterprise repositories.

## Competitive Positioning and TCO

| Dimension | JetBrains Air (`2026.3`) | Direct Rivals (`cursor` / `vscode-copilot-agent`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Bundled with JetBrains `2026.3` IDEs; free `Junie Lite`, BYO keys, or AI credits. | `cursor`: seat + usage tiers. Copilot: seat billing. | `MIT` pure-Rust core; \$0 IDE license with local `srx-llm` or BYO keys. |
| **Idle Footprint** | Exact RSS `Unmeasured` in Sharbh (JVM IntelliJ typically `>1 GiB`). | Both Electron / Chromium desktop hosts. | `<50 MB` idle `srxd` daemon + native `gpui` / `Ratatui` / `srx-mobile`. |
| **Offline / Air-Gap** | Local `ACP` works offline with local CLIs; `Cloud` tab requires JetBrains cloud. | Cloud-bound primary inference loops. | 100% air-gapped local + self-hosted `iroh`/`srx-relay` mobile sync. |
| **Extensibility** | `ACP` auto-detection, IDE `MCP` (search, debug, DB), custom base URLs. | `.cursor/` rules or `.vscode/mcp.json`. | `ACP` v2, `MCP`, `.agents/` rules, `SKILL.md`, and `WASI 0.3`. |
| **Governance / License** | Proprietary closed-source JetBrains product (`2026.3`). | Both proprietary closed-source IDEs. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **IntelliJ Enterprise Dev** | Orchestrate `Claude Code`, `Codex`, and `OpenCode` in parallel worktrees with line-anchored diffs. | Heavy JVM footprint and vendor-specific `Cloud` task accounts. | Low: BYO keys, `ACP` agents, and Git worktrees transfer cleanly. | Lightweight `<50 MB` `srxd` + CoW worktrees + `Refinery` + `srx-oracle`. |
| **Commuting Mobile Operator** | Approve commands and toggle `Queue` vs. `Send now` remotely with one disconnect switch. | Mobile `Cloud` tab depends on JetBrains cloud infrastructure. | Low: zero proprietary agent config locked inside Air mobile app. | Self-hosted E2E `srx-mobile` over `iroh` `QUIC`/`MLS` with kill switch. |
| **AppSec Architect** | Confirm every connected CLI agent shares one auditable OS sandbox and egress policy. | Confinement varies per external CLI rather than one host sandbox. | Low: wrap existing `ACP` CLIs behind uniform `srx-sandbox`. | Single fail-closed `Cedar` + `Tier2OsSandbox` gate across all agents. |

## STRIDE Threat Model

| Threat Category | Attack Vector in JetBrains Air | Current Mitigation (`2026.3`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious binary placed earlier on `PATH` hijacks 1-click CLI auto-detection. | Scans `PATH` for known CLI executables. | Pin expected absolute paths and binary digests before `ACP` registration. |
| **Tampering** | Compromised `ACP` agent or mobile relay alters queued follow-up commands. | E2E encrypted `Remote` mobile channel; closed internals. | Mutual Ed25519 `iroh` pairing, `MLS`, and signed `ApprovalReceipt` checks. |
| **Repudiation** | Parallel worktree agents apply line-anchored edits with fragmented CLI logs. | Workspace diff view and account credit history. | Hash-chained `srx-audit` WAL binding lease IDs, diffs, and `OTLP` spans. |
| **Information Disclosure** | Connected IDE `MCP` tools expose debugger/DB secrets or `Cloud` syncs repo data. | Master `Agent Hosts` toggle disables `Remote` tab cleanly. | Default `AirgapLocal` mode + `ByoProxyInjected` secret redaction + kill switch. |
| **Denial of Service** | Unbounded parallel CLI agents + JVM IDE exhaust laptop RAM and AI credits. | `Eco Modes` target credit reduction (`Undisclosed` benchmark). | `ResourceLeaseBroker` RAM/CPU caps + `5` hard SQLite cost circuit breakers. |
| **Elevation of Privilege** | One loosely sandboxed external `ACP` CLI accesses host files outside its worktree. | Confinement depends on each wrapped external CLI. | Uniform `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` per CLI. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **JVM IDE + parallel worktrees exhaust RAM** | Medium | High | Swapping slows builds, debugging, and agent loops. | OS memory pressure alert across IntelliJ PIDs. | Replace JVM orchestration hub with `<50 MB` pure-Rust `srxd`. |
| **Weakest external CLI breaks uniform sandbox** | Critical | Medium | One agent reads host creds or escapes assigned worktree. | `Cedar` audit alert or out-of-tree file write. | Confine every external `ACP` CLI inside `srx-sandbox` identically. |
| **`PATH` hijack swaps auto-detected CLI binary** | Critical | Low | Fake agent steals prompts and executes arbitrary commands. | Binary digest mismatch during `ACP` discovery. | Prompt explicit trust approval with pinned absolute path. |
| **Cloud outage pauses mobile `Cloud` tab jobs** | Medium | Medium | Commute tasks stall awaiting JetBrains cloud runner. | Cloud task timeout inside mobile companion. | Run background jobs locally/on private host via `srx-relay` (`QUIC`). |
| **`Eco Modes` downgrade misses complex bug** | Medium | Medium | Subtle logic regression passes cheap model routing. | Failed test suite or diff inspection error. | Gate merges with blind `srx-oracle` holdout tests regardless of model. |
| **Stolen phone retains `Remote` approval access** | Critical | Low | Attacker approves destructive shell commands remotely. | Unknown session approval in `srx-audit` WAL. | Flip `Agent Hosts` kill switch and revoke paired `NodeId`/`MLS` key. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Existing JetBrains IntelliJ Platform enterprise and pro developers who orchestrate multiple coding CLIs (`Claude Code`, `Codex`, `OpenCode`) inside their IDE. |
| **Positioning & Messaging** | Unified multi-agent hub in JetBrains `2026.3` IDEs that offers 1-click `ACP` detection, parallel Git worktrees, line-anchored diffs, and mobile remote steering. |
| **Distribution & Acquisition Channels** | Built-in distribution inside JetBrains `2026.3` desktop IDEs (`IntelliJ IDEA`, `RustRover`, `PyCharm`, `GoLand`, `Rider`), `iOS`/`Android` app stores, and `Junie Lite`. |
| **Pricing, Packaging & Monetization** | Proprietary bundle inside JetBrains `2026.3` IDEs. Supports free `Junie Lite` fallback, BYO API keys, external subscriptions, or JetBrains AI credits (`Undisclosed` exact tiers). |
| **Sales Motion & Adoption Loop** | Land via existing IDE install: Air auto-scans `PATH` for local CLIs, links 1-click `ACP` connectors, and pulls users into `Eco Modes` and mobile `Cloud` hand-off. |
| **Ecosystem, Partnerships & Moats** | Deep IntelliJ `MCP` tools (semantic search, debugger, DB), native `iOS`/`Android` companion (`Queue`/`Send now` plus `Agent Hosts` kill switch), and vendor-neutral `ACP` framing. |
| **Retention, Expansion & Risks** | Worktree orchestration and mobile approvals reinforce IDE retention. Risks include `>1 GiB` JVM RAM footprint, closed source, cloud-account ties, and uneven per-CLI sandboxes. |

### Sharbh Counter-GTM Playbook

* Displace JetBrains Air when JVM IntelliJ overhead (`>1 GiB` typical footprint) collides with local builds and LLMs, or when air-gapped teams reject JetBrains cloud accounts.
* Match Air's best UX inside `<50 MB` `MIT` `srxd`, `srx-ui` (`gpui`), `srx-tui`, `srx-mobile`, and self-hosted `QUIC`/`MLS` `srx-relay` (`ADR-0001`, `ADR-0002`, `ADR-0004`, `FF-014`). Include parallel CoW worktrees, line-anchored diff notes, `Queue` vs. `Send now` steering, and an `Agent Hosts` kill switch.
* Counter-message on uniform confinement and open auditability: Sharbh enforces one fail-closed `Cedar` + `Tier2OsSandbox` boundary (`ADR-0006`, `ADR-0007`) across every `ACP` CLI and `MCP` tool instead of trusting per-CLI sandboxes inside a closed JVM host.

---

## How Sharbh Surpasses or Uses This

### What Makes JetBrains Air Effective Today

* Auto-detects installed ACP agents with zero vendor-plan lock-in and BYO keys or subscriptions.
* Combines line-anchored diff comments with mobile `Queue` vs. `Send now` follow-up controls and one `Agent Hosts` kill switch.

### How Sharbh Outperforms or Uses It

* **Pure-Rust lightweight hub (`srxd` + `srx-ui` + `srx-tui`):** Delivers the same multi-agent orchestration, parallel CoW worktrees, and line-anchored diff feedback with `<50 MB` idle RSS and zero JVM overhead (`ADR-0001`, `ADR-0002`, `FF-014`).
* **Uniform OS + `Cedar` confinement (`srx-sandbox` + `srx-policy`):** Wraps every tool, MCP server, and optional ACP agent behind one fail-closed sandbox (`ADR-0006`, `ADR-0007`).
* **Self-hosted E2E mobile relay (`srx-mobile` + `srx-relay`):** Provides `Remote` approvals, `Queue` vs. `Send now` steering, and `Agent Hosts` disconnect controls over `QUIC`/`MLS` without mandatory vendor cloud accounts (`ADR-0004`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory JVM desktop IDE footprint for parallel agent orchestration.
* Vendor-account dependency for background cloud task hand-off.
* Heterogeneous, agent-defined security boundaries across connected CLIs.

---

## Primary Sources

* [JetBrains Air Product Page](https://www.jetbrains.com/air/)
* [JetBrains 2026.3 Release Overview](https://www.jetbrains.com/idea/)
* [JetBrains Air Mobile Settings Documentation](https://www.jetbrains.com/help/)

---

## Cross-References

* [JetBrains Junie Dossier](../jetbrains-junie/README.md)
* [ACP Dossier](../acp/README.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
