# GitKraken Kepler

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [gitkraken.com/kepler](https://www.gitkraken.com/kepler) (GitKraken)
* **Access & License:** **Proprietary / Closed-Source** (public preview `0.x`; requires GitKraken account)
* **Language / Stack:** Desktop application (stack details `Undisclosed`), Git worktrees, MCP client, and issue-tracker connectors
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | release `0.x preview` | status `Active` | verified `2026-12-20` (`web-search`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Integrates external agent CLIs (`Claude Code`, `Codex`, `OpenCode`) inside tasks. |
| **TUI** | None | Desktop mission-control UI. |
| **Desktop GUI** | Native | Standalone desktop ADE for managing tasks, worktrees, and agent graphs. |
| **IDE** | Companion | Links external editors (`Cursor`, VS Code) rather than replacing them. |
| **Web** | None | Local desktop mission control with external tracker integrations. |
| **Mobile** | None | No native mobile companion disclosed. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`.worktreeinclude`:** Root file using `.gitignore` syntax to copy Git-ignored local files (`.env`, certificates) into every new task worktree.
* **Built-in assistant (`Kep`):** Natural-language assistant that manages workspace tasks inside Kepler.
* **Workspace import:** Imports existing workspaces from `Conductor`, `Orca`, and `Vibe Kanban`.

---

## Core Concepts and Technical Mechanisms

* **Multi-repo `Task` container:** Binds work to an issue from Jira, Linear, Trello, GitHub, or GitLab; one task spans multiple repositories, agent sessions, terminals, and notes.
* **Live Agent Graph:** Renders tasks, sessions, turns, and tool calls visually so stalled agents surface immediately.
* **Commit graph with embedded agents:** Displays active and historical AI agents directly inside the repository commit graph alongside human commits.
* **Session forking across providers:** Branches an existing agent transcript into a new session so a developer can switch from `Claude` to `Codex` mid-task while keeping context.
* **Task spending budgets:** Assigns cost ceilings per task and halts or flags runaway loops automatically while aggregating waiting and spend metrics.
* **Automated worktree setup:** Copies `.worktreeinclude` files and runs sequential repository setup commands (such as `pnpm install`) on worktree creation.

```mermaid
flowchart LR
    Tracker["Jira / Linear / GitHub / GitLab"] --> Task["Kepler Task Container"]
    Task --> Wt["Isolated Git Worktrees (.worktreeinclude)"]
    Task --> Graph["Live Agent Graph + Commit Graph"]
    Task --> Budget["Task Cost Budget Guard"]
    Task --> Fork["Session Fork (Claude to Codex)"]
    Wt --> Changes["Changes Panel (Diff, Comment, Stage, Commit)"]
```

---

## Release Notes and Feature Evolution

* **Public Preview `0.x` (2026):** Tracked in-app under `Help -> Show release notes`. Added commit graph embedding for AI agents, per-task spending budgets with runaway alerts, cross-agent session forking, natural-language task assistant `Kep`, and workspace importers for `Conductor`, `Orca`, and `Vibe Kanban`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Setup and Account:** Manages GitKraken account authentication and global application behavior.
* **Repository Settings (`Settings -> Repositories`):** Maps local repo folders, `.worktreeinclude` rules, and sequential setup commands run during worktree creation.
* **Agent and Tool Settings:** Configures connected AI providers, custom `MCP` servers, tool permissions, and per-task budget caps.
* **Profiles and Integrations:** Stores connections to Jira, Linear, GitHub Issues, and remote SSH hosts.

---

## Developer Workflow Analysis

1. **Issue intake:** Developer selects a Jira, Linear, Trello, GitHub, or GitLab ticket to create a Kepler `Task` spanning one or more repos.
2. **Worktree provisioning:** Kepler creates isolated branches and worktrees, copies `.worktreeinclude` secrets, and executes sequential setup commands.
3. **Live supervision:** Developer watches the Agent Graph and embedded commit graph, stepping in when a budget guard flags high spend or an agent stalls.
4. **Provider pivot:** If one model stalls, developer forks the session transcript mid-task to another agent provider without losing context.
5. **Diff and land:** Developer opens the task `Changes` panel, inspects diffs, leaves review comments, stages files, and commits directly.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (proprietary desktop binary).
* **Worktree setup latency:** Depends on user-defined sequential setup commands (`pnpm install`, etc.) without CoW target cloning disclosed.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Copies `.env` and certificates into worktrees via `.worktreeinclude` and wraps external agent CLIs; does not enforce a single uniform OS + `Cedar` sandbox across all tools.
* **CVEs and advisories:** No Kepler-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Mandatory GitKraken account login, proprietary closed-source preview, and local plaintext secret copying into multiple worktrees via `.worktreeinclude`.

---

## Architectural Trade-offs and Limitations

* **Closed-source preview:** Cannot audit task orchestration, telemetry, or credential handling.
* **Secret proliferation:** Copying `.env` files into every worktree widens blast radius if any agent leaks files.
* **No local blind oracle:** Verification depends on agent self-checks rather than isolated holdout tests.

---

## How Sharbh Surpasses or Uses This

### What Makes GitKraken Kepler Effective Today

* Multi-repo `Task` container unifying issues, sessions, terminals, notes, and diffs.
* Live Agent Graph, commit-graph agent overlay, cross-provider session forking, and per-task budget guards.

### How Sharbh Outperforms or Uses It

* **Zero-copy secret injection (`srx-sandbox` proxy):** Replaces `.worktreeinclude` plaintext secret copying with host-side `ByoProxyInjected` credential injection so agents never read raw `.env` tokens (`ADR-0006`, `ADR-0007`).
* **Pure-Rust `Task` + `Refinery` + Budget breakers (`srx-kernel` + `srx-vcs`):** Combines multi-repo CoW worktrees, cross-provider session forking, commit-graph provenance, and 5 SQLite circuit breakers with `$50` `CampaignUsdCap` defaults (`FF-008`, `FF-021`).
* **Offline-first `AirgapLocal`:** Ships without mandatory vendor accounts or cloud telemetry. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Copying plaintext `.env` files or certificates into every agent worktree.
* Mandatory vendor account login for local multi-agent orchestration.
* Closed-source preview lacking verifiable sandbox isolation or blind oracles.

---

## Primary Sources

* [GitKraken Kepler Product Page](https://www.gitkraken.com/kepler)
* [GitKraken Kepler Documentation](https://help.gitkraken.com/)
* [GitKraken Kepler Community Overview](https://github.com/gitkraken)

---

## Cross-References

* [Conductor Dossier](../conductor/README.md)
* [Orca Dossier](../orca/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [JetBrains Air Dossier](../jetbrains-air/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
