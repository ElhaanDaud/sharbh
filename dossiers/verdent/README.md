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

* **Mandatory-capable `Plan Mode`:** Uses read-only permissions to inspect dependencies, ask clarifying questions on architecture and edge cases, and build a reviewable roadmap before editing any file.
* **Kanban subtask decomposition (`Verdent Deck`):** Breaks a plain-language goal into parallel subtasks tracked on a visual board.
* **Isolated parallel workers:** Spawns each subtask in its own bounded context window and isolated Git worktree or independent clone so backend, tests, and frontend execute without conflicts.
* **Local automated `Reviewer` subagent:** Scans diffs and runs checks, ranking issues `P0` to `P2` before integration.
* **Split-model routing:** Supports routing heavy planning steps to stronger models and implementation steps to faster, lower-cost models via BYOK.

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

* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Conductor Dossier](../conductor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
