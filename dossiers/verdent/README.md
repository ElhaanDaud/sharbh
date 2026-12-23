# Verdent (Verdent Deck)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [verdent.ai](https://www.verdent.ai)
* **Access & License:** **Proprietary / Commercial** (desktop app `Verdent Deck`, VS Code and JetBrains extensions, `Verdent Cloud`, optional BYOK)
* **Language / Stack:** Desktop wrapper (exact UI stack `Undisclosed`), IDE extensions, isolated worktree/clone workers, and cloud runners
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active` | verified `2026-12-20` (`web-search`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | GUI- and extension-first workflow. |
| **TUI** | None | No terminal-native TUI client. |
| **Desktop GUI** | Native | `Verdent Deck` standalone app for macOS and Windows. |
| **IDE** | Companion | Extensions for VS Code and JetBrains IDEs. |
| **Web** | Companion | `Verdent Cloud` executes background tasks remotely. |
| **Mobile** | None | No native mobile app disclosed. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Mode toggle shortcuts:** `Shift+Tab` and `Ctrl+.` switch between read-only `Plan Mode` and autonomous `Agent Mode`.
* **Built-in Reviewer subagent:** Automatically classifies findings into `P0` through `P2` severity tiers before merge.

---

## Core Concepts and Technical Mechanisms

* **Read-only `Plan Mode`:** Inspects repository dependencies with read-only permissions, asks targeted architecture questions, and builds a reviewable roadmap before any file edit.
* **Mode toggle shortcuts (`Shift+Tab` and `Ctrl+.`):** Switches the active session between read-only `Plan Mode` and write-capable `Agent Mode` inside `Verdent Deck`.
* **Kanban subtask board (`Verdent Deck`):** Splits a plain-language goal into parallel subtasks after the developer clicks `Start Building` on the desktop board.
* **Isolated `git worktree` and `git clone` workers:** Assigns each subtask to a separate context window and an isolated `git worktree` or `git clone` directory.
* **Local `Reviewer` subagent:** Inspects branch diffs and test outputs, then classifies defects into `P0`, `P1`, and `P2` severity tiers before branch integration.
* **Split-model `BYOK` routing:** Routes heavy architecture discovery to frontier models and sends parallel subtask edits to faster, lower-cost models via `BYOK`.
* **IDE companion extensions (`VS Code` and `JetBrains`):** Syncs task status, roadmap rules, and diff triage between `Verdent Deck` and `VS Code` or `JetBrains` editors.
* **Remote `Verdent Cloud` runners:** Offloads background subtasks to hosted `Verdent Cloud` runners while desktop sessions track branch progress on `macOS` and `Windows`.
* **Global and project rule files:** Stores instruction boundaries and review parameters across user-level and workspace-level rule scopes (`docs.verdent.ai`).
* **Missing OS kernel confinement:** Lacks documented `Landlock` or `Seatbelt` enforcement during `Agent Mode`, which leaves prompt-level `Plan Mode` guards unverified.
* **Sharbh `features/plan.md` and `SHA-256` gate:** Replaces closed Kanban state with Git-backed `features/plan.md` graphs and `SHA-256` signed approvals in `srx-kernel`.
* **Sharbh `Cedar` and `srxd` execution control:** Enforces read-only discovery in `srx-sandbox` (`Cedar`), bounds worker concurrency via `ResourceLeaseBroker` (`SQLite`), and logs reviews in `srx-audit.db`.

```mermaid
flowchart LR
    Goal["Plain-Language Goal"] --> Plan["Read-Only Plan Mode (Clarify + Roadmap)"]
    Plan -->|"Start Building"| Board["Verdent Deck Kanban Board"]
    Board --> W1["Worker 1 (Worktree A: Backend)"]
    Board --> W2["Worker 2 (Worktree B: Tests)"]
    Board --> W3["Worker 3 (Worktree C: UI)"]
    W1 --> Rev["Reviewer Subagent (P0-P2)"]
    W2 --> Rev
    W3 --> Rev
    Rev --> Main["Verified Branch Integration"]
```

---

## Release Notes and Feature Evolution

* **2025–2026 Releases:** Launched `Verdent Deck` desktop app (macOS and Windows) alongside VS Code and JetBrains extensions and `Verdent Cloud`. Emphasized read-only `Plan Mode` Q&A, visual Kanban task breakdown, parallel conflict-free workers, automated `P0`–`P2` `Reviewer` subagent checks, and BYOK model routing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Execution Mode:** Toggles `Plan Mode` (read-only planning) vs. `Agent Mode` (write and terminal execution) via UI or `Shift+Tab` / `Ctrl+.`.
* **Model Routing and BYOK:** Assigns distinct models for planning versus coding implementation with user API keys.
* **Rules and Subagents:** Stores global and project-level instruction boundaries and review parameters.
* **Workspace Strategy:** Provisions isolated worktree or clone directories per concurrent subtask.

---

## Developer Workflow Analysis

1. **Prompt and clarify:** Developer enters a high-level goal in `Plan Mode`; agent reads the codebase read-only and asks targeted architecture questions.
2. **Approve plan:** Developer adjusts roadmap rules and clicks `Start Building`.
3. **Parallel dispatch:** `Verdent Deck` splits subtasks onto a Kanban board and dispatches concurrent isolated workers (for example backend, tests, UI).
4. **Automated triage:** Local `Reviewer` subagent checks diffs, runs tests, and outputs prioritized `P0`–`P2` findings.
5. **Integrate:** Developer resolves flagged items and merges verified branches.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (proprietary desktop binary).
* **OS gap:** macOS and Windows desktop builds listed; Linux native desktop build is `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Read-only `Plan Mode` restricts edits during planning; OS-level kernel sandboxing during `Agent Mode` execution is `Undisclosed`.
* **CVEs and advisories:** No Verdent-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Closed-source core, no CLI/TUI surface for SSH or headless CI, and unclear Linux desktop support.

---

## Architectural Trade-offs and Limitations

* **No CLI/TUI parity:** Developers working over SSH or inside terminal multiplexers cannot drive `Verdent Deck` natively.
* **Proprietary planner and reviewer:** Cannot inspect, verify, or customize the Kanban planner or `P0`–`P2` reviewer prompts in an `MIT` workspace.
* **Unverified runtime confinement:** Lacks documented `Landlock`/`Seatbelt`/microVM boundaries for `Agent Mode`.

---

## SWOT Analysis

* **Strengths**
  * Clear read-only `Plan Mode` (`Shift+Tab`, `Ctrl+.`) clarifies edge cases before file edits.
  * Kanban decomposition dispatches parallel isolated workers with `P0`–`P2` `Reviewer` checks.
  * Split BYOK model routing separates planning models from lower-cost coding models.
* **Weaknesses**
  * Zero CLI or TUI surface blocks SSH sessions, terminal multiplexers, and headless CI.
  * Proprietary closed-source core and planner; Linux native desktop build remains `Undisclosed`.
  * OS-level kernel confinement during `Agent Mode` execution is `Undisclosed`.
* **Opportunities**
  * Sharbh pairs SHA-256 signed `features/plan.md` approvals with Git-native Kanban task graphs.
  * Enforces read-only `Plan Mode` at the OS kernel and `Cedar` boundary across six surfaces.
* **Threats**
  * Prompt-level read-only modes risk silent bypass without kernel-level write denials.
  * GUI-only tools lose adoption among SSH, Linux, and headless CI engineering teams.

---

## STRIDE Threat Model

| Category | Threat in `Verdent` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered plan approval or unverified `Verdent Cloud` token | Unauthorized parallel worker dispatch | SHA-256 signed plan approval inside `srx-kernel` |
| **Tampering** | Prompt injection bypasses soft `Plan Mode` guard | Unwanted edits during planning phase | Kernel-enforced read-only `srx-sandbox` (`ADR-0007`) |
| **Repudiation** | Proprietary Kanban state lives outside Git history | Missing proof of plan-to-commit link | Git-versioned `features/plan.md` + `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | `Verdent Cloud` processes private repos and BYOK keys | Third-party cloud exposure of source | Local-first offline `srxd` keeps keys sealed locally |
| **Denial of Service** | Unbounded parallel workers exhaust local RAM or quotas | Host slowdown or partial failed builds | `ResourceLeaseBroker` + SQLite circuit breakers |
| **Elevation of Privilege** | `Agent Mode` runs without documented OS sandbox | Host compromise from generated commands | Default-deny `Cedar` + OS isolation (`ADR-0007`) |

---

## Competitive Positioning and TCO

| Dimension | `Verdent` (`Verdent Deck` + Cloud) | Sharbh (`srx-kernel` + `EGM`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | Proprietary commercial binary + extensions | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Commercial desktop/cloud tiers + BYOK | Free local-first; BYOK or local models | Zero seat rent |
| **Idle RSS / Footprint** | Proprietary desktop binary (`Unmeasured`) | Native pure-Rust `srx-ui` + `srxd` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | `Verdent Cloud` requires network access | Full offline `Plan` and `Refinery` loop | `AirgapLocal` default |
| **Surface Parity** | Desktop (macOS/Win) + IDE extensions only | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet | Six-surface parity |
| **Read-Only Plan Gate** | App-level `Plan Mode` toggle | Kernel + `Cedar` enforced read-only | Fail-closed default |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Tech-lead engineer:** Clarifies architecture before dispatching parallel subtasks; switching to `features/plan.md` keeps Kanban clarity with zero proprietary lock-in.
* **Linux or SSH engineer:** Runs identical plan and review loops over SSH; migration off GUI-only `Verdent Deck` removes platform exclusion friction.
* **Security team:** Verifies read-only planning holds under attack; moving to `Cedar` kernel enforcement removes audit friction.
* **CI automation team:** Executes headless `P0`–`P2` cold reviews; switching to `srx` CLI removes manual GUI-click friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Plan Mode write leak** | Read-only enforced by prompt rather than OS | Unexpected edits during discovery phase | High | Kernel read-only bind + `Cedar` policy (`ADR-0007`) |
| **SSH/CI workflow gap** | Missing CLI and TUI surfaces | Cannot automate or steer tasks remotely | High | Single daemon `srxd` driving six surfaces (`ADR-0001`) |
| **Lost board history** | Kanban state held in closed local storage | Plan-to-commit traceability breaks | Medium | Repository-backed `features/plan.md` + `srx-audit.db` |
| **Linux team exclusion** | No disclosed native Linux desktop build | Split tooling across engineering org | Medium | Cross-OS pure-Rust `srx-ui` on macOS/Linux/Windows |
| **Uninspected reviewer miss** | Closed `P0`–`P2` reviewer prompts hide gaps | Critical bugs slip into merge branch | High | Open cold `EGM` review + `Refinery` holdouts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Tech leads and product engineers on macOS or Windows who want `Plan Mode` Q&A, visual Kanban splits, and automated `P0`–`P2` diff triage. |
| **Positioning & Messaging** | Multi-agent suite (`Verdent Deck`, IDE extensions, `Verdent Cloud`) that turns plain-language goals into parallel worktree subtasks with cold review. |
| **Distribution & Acquisition Channels** | Commercial web funnel (`verdent.ai`, `docs.verdent.ai`), `Verdent Deck` desktop installers (macOS/Windows), and VS Code / JetBrains marketplaces. |
| **Pricing, Packaging & Monetization** | Proprietary commercial desktop and `Verdent Cloud` subscription tiers paired with optional BYOK split-model routing (`Undisclosed` seat/cloud prices). |
| **Sales Motion & Adoption Loop** | Self-serve desktop or IDE extension install with read-only `Plan Mode` (`Shift+Tab`, `Ctrl+.`) expands into `Verdent Cloud` remote runners. |
| **Ecosystem, Partnerships & Moats** | Visual Kanban board tied to isolated worktree/clone workers, split planner/coder BYOK routing, and built-in `P0`–`P2` `Reviewer` triage. |
| **Retention, Expansion & Risks** | Zero CLI/TUI parity blocks SSH and headless CI. Native Linux desktop support and `Agent Mode` OS sandboxing both remain `Undisclosed`. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win Linux, SSH, and security-first teams excluded by GUI-only `Verdent Deck` and missing CLI/TUI automation. Also target proprietary `P0`–`P2` prompts and soft prompt-level `Plan Mode` gates.
* **Concrete migration & proof-of-value motion:** Move Kanban workflows to Git-backed `features/plan.md` graphs with SHA-256 plan approvals in `srx-kernel` (`ADR-0003`, `FF-018`, `specs/kernel.md`). Enforce read-only `Plan Mode` at the kernel + `Cedar` boundary (`ADR-0007`), drive six surfaces from `<50 MB` `srxd` (`ADR-0001`), and run open cold `EGM` + `Refinery` holdouts in `srx-audit.db`.
* **Crisp counter-messaging:** Deliver `Plan Mode` clarity, parallel CoW worktrees, and `P0`–`P2` review across CLI, SSH TUI, Desktop, Web, Mobile, and Tablet under an auditable `MIT` core with zero seat rent.

---

## How Sharbh Surpasses or Uses This

### What Makes Verdent Effective Today

* Read-only `Plan Mode` clarification loop prevents premature edits on ambiguous tasks.
* Kanban decomposition into parallel isolated workers with `P0`–`P2` cold review matches tech-lead mental models.

### How Sharbh Outperforms or Uses It

* **SHA-256 plan approval + Git-native Kanban (`features/plan.md` + `srx-kernel`):** Replaces proprietary boards with repository-backed Markdown task graphs and cryptographically signed plan approvals (`ADR-0003`, `FF-018`).
* **6-surface parity (`CLI`, `TUI`, `Desktop`, `Web`, `Mobile`, `Tablet`):** Drives the exact same plan/parallel/review workflow from SSH TUIs, headless CI, and 3-OS native desktops (`ADR-0001`).
* **OS-enforced read-only planning (`srx-sandbox` + `Cedar`):** Enforces read-only `Plan Mode` at the kernel boundary instead of prompt-level flags (`ADR-0007`), paired with cold `EGM` adversarial review and `Refinery` merge queues. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* GUI-only workflow lacking CLI and SSH TUI parity.
* Prompt-only read-only planning without kernel-level `Cedar` enforcement.
* Proprietary cloud dependency and missing Linux desktop build.

---

## Primary Sources

* [Verdent Official Site](https://www.verdent.ai)
* [Verdent Documentation](https://docs.verdent.ai)
* [Macroscope Verdent Analysis](https://macroscope.com)

---

## Cross-References

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Conductor Dossier](../conductor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
