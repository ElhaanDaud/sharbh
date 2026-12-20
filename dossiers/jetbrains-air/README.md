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
* **Air Mobile Companion (`iOS` / `Android`, 2026):** Shipped E2E encrypted remote approvals, command confirmations, follow-up queuing, and seamless mobile-to-desktop cloud task hand-off.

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
