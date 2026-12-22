# Agentastic

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [agentastic.dev](https://agentastic.dev)
* **Access & License:** **Proprietary / Commercial** (free Hobby desktop tier with BYO subscriptions/keys; paid Pro, Teams, and Agentastic Cloud tiers)
* **Language / Stack:** Native macOS (`SwiftUI`, `AppKit`, `CodeEdit`, embedded `Ghostty` terminal, embedded `Chromium` browser), Apple/Docker containers
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active` | verified `2026-12-20` (`web-search`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps `30+` external agent CLIs inside integrated terminal panes. |
| **TUI** | Partial | Embeds terminal sessions using `Ghostty` rendering. |
| **Desktop GUI** | Native | macOS `14.0` (Sonoma)+ native `SwiftUI`/`AppKit` app (Apple Silicon and Intel). |
| **IDE** | Full | Built-in `CodeEdit` editor, unified/side-by-side diff viewer, `Cmd+P` fuzzy search. |
| **Web** | Companion | Agentastic Cloud hosts background 24/7 tasks when the Mac sleeps. |
| **Mobile** | Companion | iPhone (TestFlight) and Android companion apps monitor progress. |
| **Tablet** | Companion | Mobile companion scales to tablet viewports. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Container backends:** Supports macOS Apple containers and Docker containers alongside Git worktrees.
* **Built-in agent catalog:** Ships definitions for `30+` coding agents runnable either in terminal mode or structured chat mode.

---

## Core Concepts and Technical Mechanisms

* **One task = one worktree = one terminal:** Strict isolation model assigning every agent task its own Git worktree, Apple container, or Docker container.
* **Native macOS shell + `Ghostty` panes:** Pairs `SwiftUI`/`AppKit` chrome with `CodeEdit` buffers and GPU-accelerated `Ghostty` terminal sessions.
* **Dual execution modes:** Lets users run agents inside raw terminal panes or structured chat UIs.
* **Diff commenting back to agents:** Unified and side-by-side diff views let developers attach line comments and send feedback directly back to the active agent.
* **Embedded Chromium Design Mode:** Bundles a browser pane with Design Mode for inspecting and guiding frontend UI changes.
* **SSH and cloud offload:** Dispatches agent sessions locally, over SSH, or to Agentastic Cloud for continuous execution when the laptop sleeps.
* **Built-in agent catalog:** Ships preconfigured definitions for `30+` external CLI agents across `terminal` and `chat` modes.
* **Container runtime options:** Selects among `Git` worktrees, macOS `Apple containers`, and `Docker` containers per task.
* **Companion mobile steering:** Monitors active tasks from `iOS` (`TestFlight`) and `Android` companion layouts across tablet viewports.
* **Cross-OS Sharbh upgrade:** Replaces `SwiftUI`/`AppKit` and embedded `Chromium` with 3-OS pure-Rust `srx-ui`, `srx-pty`, `srx-sandbox`, and `srx-relay` (`MIT`).

```mermaid
flowchart LR
    App["Agentastic macOS (SwiftUI + CodeEdit)"] --> Wt["Task = Worktree / Container"]
    Wt --> Term["Embedded Ghostty Terminal"]
    Wt --> Chat["Structured Chat Mode"]
    App --> Diff["Line-Comment Diff Viewer"]
    App --> Browser["Embedded Chromium Design Mode"]
    App --> Cloud["SSH / Agentastic Cloud 24x7"]
    Mobile["iOS / Android Companion"] --> Cloud
```

---

## Release Notes and Feature Evolution

* **2025–2026 Desktop Releases:** Expanded built-in definitions to `30+` CLI agents, added Apple container isolation alongside Docker and Git worktrees, embedded `Ghostty` terminal rendering and `CodeEdit`, shipped Chromium Design Mode, added iOS TestFlight and Android companions, and launched `Agentastic Cloud` for 24/7 offline execution.

---

## Application Settings, Keybindings, and Configuration Schema

* **Keybindings:** `Cmd+P` opens fuzzy file search across active worktrees.
* **Isolation Backend:** Selects per-task runtime among Git worktree, Apple container, or Docker container.
* **Agent Definitions:** Configures BYO subscriptions and API keys for `30+` external CLIs without mandatory paid desktop sign-in on Hobby tier.
* **Remote Targets:** Registers SSH hosts and cloud sandbox providers plus Agentastic Cloud account tiers (`Hobby`, `A+`, `Pro`, `Teams`).

---

## Developer Workflow Analysis

1. **Zero-signup local start:** Developer installs the macOS app and runs existing BYO agent subscriptions immediately on the free Hobby tier.
2. **Parallel factory launch:** Developer spawns multiple tasks, each pinned to one Git worktree or container and one `Ghostty` terminal session.
3. **Interactive inspection:** Developer navigates code with `Cmd+P`, inspects UI changes inside embedded Chromium Design Mode, and reviews unified diffs.
4. **Feedback loop:** Developer leaves line comments on diffs and routes them back into the owning agent session.
5. **Overnight continuation:** Developer pushes long tasks to SSH hosts or Agentastic Cloud and checks progress from iPhone or Android.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native `SwiftUI` shell plus embedded `Chromium` browser raises RAM when Design Mode loads).
* **OS requirement:** Requires macOS `14.0` (Sonoma) or later; zero Linux or Windows native desktop build.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Strong optional isolation when Apple containers or Docker are selected; weaker when running plain host worktrees wrapping external CLIs.
* **CVEs and advisories:** No Agentastic-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** macOS-only native desktop excludes Linux and Windows teams; embedding Chromium adds RAM overhead compared to pure native rendering.

---

## Architectural Trade-offs and Limitations

* **Single-OS lock-in:** `SwiftUI` and `AppKit` prevent sharing the desktop core across Linux and Windows.
* **Wrapper-heavy runtime:** Orchestrates `30+` external agents rather than shipping one audited pure-Rust agent kernel.
* **Proprietary core:** Closed-source orchestration and cloud tiers block `MIT` reuse or air-gapped self-hosting.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Native macOS `SwiftUI`/`AppKit` + `Ghostty` + `CodeEdit`, "one task = one worktree = one terminal" UX, Apple/Docker containers, `30+` CLI agents, line-comment diffs, and iOS/Android companions. |
| **Weaknesses** | Proprietary closed-source core, macOS `14.0+` single-OS lock-in, embedded `Chromium` Design Mode RAM cost, and wrapper-heavy orchestration instead of one audited kernel. |
| **Opportunities** | Deliver the same crisp isolation UX and line-comment diff loop cross-platform on macOS, Linux, and Windows via pure-Rust `srx-ui`, `srx-pty`, and Tier-1 microVMs (`ADR-0008`). |
| **Threats** | Closed `Agentastic Cloud` creates vendor lock-in for 24/7 tasks; plain host worktrees lack OS confinement when wrapping `30+` external CLIs. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Agentastic`** | Proprietary (`Hobby` `$0` BYO; `A+`, `Pro`, `Teams`, Cloud `Undisclosed` exact prices in dossier) | macOS-only native orchestrator with `Ghostty`, `CodeEdit`, and `Chromium` Design Mode. | Excludes Linux/Windows teams; closed-source cloud tier. |
| **`Sharbh srx-ui` + `srx-relay`** | `MIT` (`$0` core software) | 3-OS native GPU desktop (`ADR-0001`, `ADR-0005`), Tier-1 microVMs (`ADR-0008`), and self-hosted 24/7 relay. | Replaces `30+` CLI wrappers with one pure-Rust `srx-agent`. |
| **`Conductor` / `Superset`** | Separate orchestrator ecosystems (`Undisclosed` parity in dossier) | Alternative desktop worktree orchestrators. | Lack unified 3-OS pure-Rust `MIT` ADE core + `srx-oracle`. |

* **Pricing and resource TCO:** `Hobby` desktop tier is free with BYO keys/subscriptions; paid `A+`, `Pro`, `Teams`, and `Agentastic Cloud` prices remain `Undisclosed` in the dossier. Exact `SwiftUI` + `Chromium` idle RSS remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS Parallel Agent Operator Persona:** Runs multiple BYO CLI subscriptions in isolated worktrees or Apple containers with `Cmd+P` navigation and line-comment diffs.
* **Frontend Design Reviewer:** Inspects UI updates in embedded Chromium Design Mode and sends visual feedback to the owning agent.
* **Cross-OS Engineering Team:** Migrates off macOS-only `SwiftUI` and proprietary cloud tiers to 3-OS `MIT` Sharbh with self-hosted `srx-relay`.
* **Switching costs:** Low for BYO API keys, SSH hosts, and Git worktrees; moderate for moving 24/7 background tasks off `Agentastic Cloud` to `srxd` + `srx-relay`.

---

## STRIDE Threat Model

| Threat | Mechanism in `Agentastic` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Remote companion or SSH connection attaches to an unverified session host. | Enforce E2E encrypted pairing and peer auth on self-hosted `srx-relay`. |
| **Tampering** | Plain host worktree mode lets wrapped external CLIs mutate sibling configs. | Default to Tier-1 hardware microVMs (`ADR-0008`) inside `srx-sandbox`. |
| **Repudiation** | Closed orchestration across `30+` external CLIs fragments audit trails. | Run one audited pure-Rust `srx-agent` recording immutable `ChangeId` logs. |
| **Information Disclosure** | `Agentastic Cloud` executes private repositories on proprietary remote hosts. | Keep 24/7 execution on user-owned machines via self-hosted `srxd` + `srx-relay`. |
| **Denial of Service** | Embedded `Chromium` Design Mode spikes RAM alongside parallel containers. | Avoid embedded Chromium inside core editor chrome; share native GPU `srx-ui`. |
| **Elevation of Privilege** | Vulnerable external CLI runs unconfined when Apple/Docker containers are off. | Enforce fail-closed `srx-sandbox` isolation across macOS, Linux, and Windows. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Linux / Windows engineers blocked by macOS lock-in** | High | High | Team onboarding check | Ship unified 3-OS pure-Rust `srx-ui` (`ADR-0001`, `ADR-0005`). |
| **RAM spike when `Chromium` Design Mode opens** | Medium | High | OS memory pressure alert | Use native lightweight preview rendering outside core editor chrome. |
| **Unconfined CLI escapes plain host worktree** | High | Medium | Sandbox audit failure | Default every agent task to Tier-1 microVM isolation (`ADR-0008`). |
| **Cloud outage halts 24/7 background tasks** | Medium | Low | Remote health-check timeout | Self-host overnight runs via `srxd` + `srx-relay`. |
| **Behavior drift across `30+` wrapped CLI versions** | Medium | Medium | Task schema mismatch | Standardize on one first-party `MIT` `srx-agent` kernel. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS `14.0+` solo developers and AI-native teams who run parallel coding agents with native `Ghostty` panes, `CodeEdit`, and mobile check-ins. |
| **Positioning & Messaging** | Polished native macOS orchestrator ("one task = one worktree = one terminal") that wraps `30+` external CLIs with line-comment diffs and Chromium Design Mode. |
| **Distribution & Acquisition Channels** | Direct website distribution (`agentastic.dev`, `agentastic.com`) plus iOS TestFlight and Android companion apps (`Undisclosed` source repo). |
| **Pricing, Packaging & Monetization** | Freemium commercial tiers: free `Hobby` desktop tier with BYO keys/subscriptions, plus paid `A+`, `Pro`, `Teams`, and `Agentastic Cloud` (`Undisclosed` exact prices). |
| **Sales Motion & Adoption Loop** | Zero-signup `Hobby` install with BYO keys, parallel worktree/Apple-container workflow with `Cmd+P` and Design Mode, and paid conversion for 24/7 `Agentastic Cloud` offload. |
| **Ecosystem, Partnerships & Moats** | Polished `SwiftUI`/`AppKit` + `Ghostty` + `CodeEdit` ergonomics and `30+` preconfigured CLI profiles create macOS-user attachment without open-source lock-in protection. |
| **Retention, Expansion & Risks** | Line-comment diff loops and iOS/Android companions boost stickiness; macOS-only single-OS lock-in, embedded Chromium RAM cost, closed cloud custody, and wrapper drift limit cross-OS enterprise expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target mixed-OS teams locked out of Linux and Windows by `SwiftUI`, or security teams that block private repo execution on proprietary `Agentastic Cloud`.
* **Migration & proof-of-value motion:** Migrate "one task = one worktree = one terminal" and line-comment diff flows onto `MIT` 3-OS pure-Rust `srx-ui`, `srx-pty`, and `srx-agent`. Pair `ADR-0008` Tier-1 microVMs with self-hosted `srxd` + `srx-relay` (`ADR-0001`, `ADR-0005`).
* **Crisp counter-messaging:** Market Sharbh as open `MIT` cross-OS native speed—matching macOS smoothness on Linux and Windows with zero Chromium bloat and zero cloud lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes Agentastic Effective Today

* Crisp "one task = one worktree = one terminal" mental model with Apple container support.
* Native UI feel (`Ghostty` + `CodeEdit`) plus free Hobby BYO local mode and line-comment diff loops.

### How Sharbh Outperforms or Uses It

* **3-OS pure-Rust desktop (`srx-ui` + `srx-pty`):** Delivers the same GPU-accelerated native speed across macOS, Linux, and Windows from one `Rust` codebase with zero `SwiftUI` lock-in (`ADR-0001`, `ADR-0005`).
* **Native agent kernel + Tier-1 microVMs (`srx-agent` + `srx-sandbox`):** Replaces external CLI wrapping with a first-party Rust engine and `ADR-0008` hardware microVM isolation across all three OSes.
* **Self-hosted 24/7 relay (`srxd` + `srx-relay`):** Keeps overnight execution on user-owned machines with E2E encrypted mobile steering. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* macOS-only native GUI architecture excluding Linux and Windows engineers.
* Embedded Chromium browser memory tax inside core editor chrome.
* Proprietary cloud tier for continuous 24/7 background tasks.

---

## Primary Sources

* [Agentastic Official Site](https://agentastic.dev)
* [Agentastic Pricing and Cloud Tiers](https://agentastic.com)
* [MacAIApps Agentastic Review](https://macaiapps.com)

---

## Cross-References

* [Conductor Dossier](../conductor/README.md)
* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
