# GitHub Agent HQ / Copilot Mission Control

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [GitHub Copilot](https://github.com/features/copilot) | [GitHub Agent HQ Docs](https://docs.github.com/en/copilot)
* **Access & License:** **Proprietary** SaaS and IDE control plane (bundled in GitHub Copilot Pro / Pro+ / Max and Enterprise tiers; metered by AI Credits and GitHub Actions minutes)
* **Language / Stack:** Proprietary GitHub cloud control plane across GitHub.com, VS Code, JetBrains, GitHub CLI, and GitHub Mobile; ephemeral compute on GitHub Actions runners and Codespaces
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Agent HQ / Mission Control**
<!-- srx:research:start -->
* **Verified Snapshot:** source `github.com/features/copilot` (Agent HQ + Mission Control) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | GitHub CLI monitors, lists, and opens cloud agent sessions and PRs. |
| **TUI** | None | No standalone offline terminal control plane ships. |
| **Desktop GUI** | Indirect | Managed via VS Code, JetBrains, and GitHub Desktop PR handoffs. |
| **IDE** | Full | Mission Control syncs active cloud sessions directly into VS Code and JetBrains. |
| **Web** | Full | Primary GitHub.com Agent tab and Mission Control dashboard with live logs and diffs. |
| **Mobile** | Full | GitHub Mobile monitors progress, steers runs, and reviews draft PRs on the go. |
| **Tablet** | Partial | Accessible via responsive GitHub web and Mobile apps. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Third-party agent routing:** Qualifying Copilot subscriptions route issues directly to Copilot coding agent, Anthropic `Claude Code`, OpenAI `Codex`, Google, xAI, and Cognition agents inside one PR feed.
* **Parallel comparative runs:** Developers assign the same GitHub Issue to competing agents simultaneously to compare reasoning and PR diffs.
* **Mid-run steering controls:** Mission Control supports pausing, refining via chat or review comments, and restarting sessions without waiting for full run completion.
* **Enterprise governance layer:** Ties execution directly into branch protection rules, required code reviews, `CodeQL` checks, `RBAC`, `SCIM`, and AI Credit budgets.

---

## Core Concepts and Technical Mechanisms

`GitHub Agent HQ` / `Copilot Mission Control` (`Proprietary`, verified `2026-12-20`) is GitHub's cloud multi-agent control plane unifying Copilot and partner coding agents across Issues, PRs, Actions runners, IDEs, web, and mobile.

* **Multi-agent PR aggregator:** Normalizes heterogeneous cloud coding agents onto standard `GitHub Issues`, branches, `Pull Requests`, and `check-runs`.
* **Cross-surface session handoff:** Moves active tasks between `GitHub Mobile`, web `Mission Control`, `VS Code`, `JetBrains`, `Codespaces`, and `GitHub CLI`.
* **Ephemeral cloud sandboxes:** Executes agent jobs inside `GitHub Actions` runners governed by organization policies and firewall rules.
* **Unified billing and admin policy:** Controls which teams access specific third-party agent vendors inside one enterprise contract (`AI Credits`).
* **Partner agent routing:** Dispatches qualifying issues to `Copilot`, `Claude Code`, `Codex`, Google, xAI, and Cognition agents from one queue.
* **Parallel comparative runs:** Launches competing partner agents against the same issue simultaneously to inspect side-by-side `PR` diffs.
* **Mid-run steering:** Lets reviewers pause, comment, refine, and restart cloud sessions without discarding prior progress.
* **Branch-protection binding:** Enforces existing required reviews, `CodeQL` scans, and `check-runs` before any agent `PR` merges.
* **Enterprise IAM alignment:** Reuses GitHub `RBAC`, `SCIM`, and metered `AI Credit` admin controls across teams.
* **GitHub-only authority:** Anchors session state exclusively inside proprietary GitHub SaaS rather than local offline `Git`/`SQLite` stores.

```mermaid
flowchart LR
    Issue["GitHub Issue / Task"] --> Hq["GitHub Agent HQ (Mission Control)"]
    Hq --> Ag1["Copilot Coding Agent"]
    Hq --> Ag2["Claude Code / Codex / Partner Agents"]
    Ag1 --> Runner["Ephemeral Actions Runner / Codespace"]
    Ag2 --> Runner
    Runner --> Pr["Branch + Draft PR + CodeQL Check-Run"]
    Pr --> Review["Web / Mobile / VS Code Steering"]
```

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `manual`):** Commercial GitHub SaaS feature set bundling Agent HQ multi-agent routing and Mission Control across Pro / Pro+ / Max and Enterprise tiers.
* **Cross-surface expansion:** Syncs cloud sessions across GitHub.com, VS Code, JetBrains, GitHub CLI, and GitHub Mobile.
* **Sharbh intake status (verified `2026-12-20`):** Git-standard remote **`Interop`** only; zero proprietary SDK coupling inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Copilot tier (Pro/Pro+/Max/Ent) | Billing | Gates third-party partner agent routing | External subscription only |
| AI Credits + Actions minutes | Metering | Caps cloud agent compute spend | Replaced locally by SQLite caps |
| Branch protection + `CodeQL` | Repo policy | Gates agent PR merge readiness | Mirrored by Refinery + `srx-verify` |
| `RBAC` / `SCIM` / Firewall | Org admin | Controls vendor access & egress | Mirrored locally by `Cedar` |
| GitHub Issues / PRs / Check-runs | Git API | Standard remote task interface | Only Sharbh `Interop` boundary |

---

## Developer Workflow Analysis

1. **Issue assignment:** Engineer assigns a GitHub Issue to one or more partner agents inside Agent HQ web, IDE, or Mobile.
2. **Cloud execution & steering:** Ephemeral Actions runners or Codespaces build branches and draft PRs while reviewers steer runs mid-flight.
3. **Sharbh bridge:** Teams subscribed to Agent HQ pull candidate PR branches into local `srx-vcs` worktrees and gate merges via local `srx-oracle` and Refinery.

---

## Empirical Metrics and Benchmarks

* **Adoption and session volume:** Active enterprise seat counts and cross-agent success rates remain `Undisclosed` in fixed public tables.
* **Compute burn rate:** Parallel cloud agent runs consume Actions minutes and metered AI Credits rapidly (`Unmeasured` standardized cost per merged PR).
* **Feedback latency:** Cloud runner cold-start plus checkout/build duration exceeds local warm CoW worktrees (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Platform and billing lock-in:** Hard-coupled to GitHub-hosted repositories, Actions compute, Copilot subscriptions, and metered AI Credits.
* **Cloud-only orchestration:** Poor fit for offline `Airgap-Local` repositories, rapid inner-loop compile/debug cycles, or cross-repo local refactors.
* **Proprietary control plane:** Closed SaaS logic cannot be self-hosted, forked, or audited outside GitHub Enterprise terms.
* **Credit exhaustion spikes:** Assigning one issue to multiple partner agents multiplies Actions and AI Credit consumption silently without strict local budgets.
* **No local `ChangeId` provenance:** Tracks work at GitHub PR/commit boundaries rather than local sub-commit edit-to-prompt logs.
* **Single-forge coupling:** Offers no parity for self-hosted `GitLab`, `Gitea`, `Forgejo`, or local `jj`/`Radicle` repositories.
* **CVE status:** `Undisclosed` (proprietary SaaS); monitor GitHub security bulletins and Actions runner firewall policies.

---

## SWOT Analysis

* **Strengths:** Single-pane PR aggregation across partner agents; mature enterprise `RBAC`/`SCIM`/`CodeQL` gates; strong cross-surface web/IDE/Mobile handoff.
* **Weaknesses:** Proprietary SaaS lock-in; cloud-only (no `Airgap-Local`); metered AI Credits + Actions minutes burn; PR-centric latency.
* **Opportunities:** Consume Agent HQ PRs over standard Git protocols while running fast offline parallel worktrees locally in Sharbh.
* **Threats:** Multi-agent fan-out spikes enterprise compute bills; single-forge coupling leaves `GitLab`/`Forgejo`/`jj` teams stranded.

### Strategic Takeaways

* Interact with Agent HQ strictly over standard GitHub Issues, PRs, and check-runs—zero proprietary SDKs inside `srxd`.
* Deliver faster, offline, forge-neutral parallel orchestration locally inside `srx-kernel`, `srx-vcs`, and `srx-ui`.

---

## Competitive Positioning and TCO

| Dimension | `GitHub Agent HQ` (`Proprietary` SaaS) | `Claude Code Web` / `Codex Cloud` | `srx-kernel` + `srx-ui` (Local) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Paid tier + AI Credits + Actions min | Vendor SaaS subscription | `MIT` (`$0` + BYO model) | Core strictly `MIT` |
| **Forge Support** | GitHub-only | GitHub-centric | Any Git / `jj` / `Forgejo` / `GitLab` | Forge-neutral |
| **Offline / Air-Gap** | None (cloud SaaS) | None (cloud SaaS) | Full offline + `mistral.rs` | Local-first |
| **Latency / Loop** | Cloud runner cold-start (PR loop) | Cloud container | CoW worktree + `<200 ms` `VerifyLane 0` | `<16 ms` UI |
| **Sharbh Status** | Git-standard remote `Interop` | Remote `Interop` | Primary ADE control plane | Zero SaaS lock-in |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise Eng VP** | Govern partner agents centrally. | Fragmented billing & audit trails. | High on GitHub Enterprise. | Clean Git PR `Interop`. |
| **Mobile-First Dev** | Steer cloud tasks away from desk. | No local offline session resume. | Medium; GitHub Mobile sync. | `srx` relay + local kernel. |
| **Air-Gapped Team** | Run parallel coding agents offline. | SaaS-only cloud control plane. | Zero; stay local in Sharbh. | `srx-kernel` + local weights. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious partner agent PR mimics human. | GitHub App attribution. | Enforce `VerificationEnvelope` on pull. |
| **Tampering** | Prompt injection in Issue alters runner. | Branch protection + firewall. | Restrict write scopes per cloud runner. |
| **Repudiation** | Missing sub-commit prompt provenance. | PR/commit-level audit log. | Record local `ChangeId` logs in Sharbh. |
| **Information Disclosure** | Source sent to third-party partner vendor. | Org admin vendor allowlist. | Enforce `Airgap-Local` for private repos. |
| **Denial of Service** | Parallel runs exhaust AI Credits/Actions. | Org credit budgets. | Hard SQLite circuit breakers locally. |
| **Elevation of Privilege** | Cloud runner reaches private networks. | Org firewall rules. | Audit runner egress & secret scopes. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Multi-agent credit spike** | High | High | Unexpected monthly invoice | Billing threshold alert | Enforce single-agent default & caps. |
| **Cloud outage halts triage** | Medium | Low | Blocked remote sessions | Status page / timeout | Continue locally in offline `srx-vcs`. |
| **Single-forge lock-in trap** | High | Medium | Painful `GitLab`/`Forgejo` move | Architecture review | Keep orchestration Git-standard. |
| **Unreviewed partner PR merge** | High | Medium | Regressions on `main` | Required `CodeQL`/CI | Gate through local Refinery checks. |
| **No sub-commit edit audit** | Low | High | Coarse provenance history | Audit review | Retain local `srx-audit.db` trails. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise engineering VPs and GitHub-first teams using Copilot Pro, Pro+, Max, or Enterprise across VS Code, JetBrains, and GitHub Mobile. |
| **Positioning & Messaging** | Single-pane cloud Mission Control uniting Copilot, `Claude Code`, `Codex`, Google, xAI, and Cognition inside GitHub Issues and PRs. |
| **Distribution & Acquisition Channels** | Bundled natively into GitHub.com Agent tabs, VS Code, JetBrains, GitHub CLI, Codespaces, and GitHub Mobile with zero separate install. |
| **Pricing, Packaging & Monetization** | Proprietary SaaS bundled in paid Copilot tiers plus metered AI Credits and Actions minutes; seat counts and per-PR cost stay `Undisclosed` or `Unmeasured`. |
| **Sales Motion & Adoption Loop** | Land-and-expand via GitHub Enterprise contracts (`RBAC`, `SCIM`), assigning Issues to parallel partner agents for side-by-side draft PR diffs. |
| **Ecosystem, Partnerships & Moats** | Multi-vendor routing moat backed by branch protection, `CodeQL`, `check-runs`, and ephemeral `GitHub Actions` runners across GitHub-hosted repositories. |
| **Retention, Expansion & Risks** | Deep GitHub Enterprise lock-in; parallel comparative runs multiply AI Credit burn, while single-forge coupling excludes `GitLab`, `Forgejo`, and `Airgap-Local` teams. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position Sharbh as a Git-standard `Interop` companion that consumes Agent HQ branches and PRs without proprietary SDK coupling (`FF-ORC-002`).
* **Zero-lock-in local expansion:** Move teams from cloud runner cold-starts to offline `srx-kernel`, `srx-vcs` CoW worktrees, `Refinery`, and `srx-oracle` blind holdouts (`ADR-0002`, `ADR-0004`, `ADR-0008`).
* **Boundary messaging:** Keep Agent HQ strictly optional so forge-neutral `GitLab`, `Forgejo`, `jj`, and `Airgap-Local` workflows run natively in `MIT` Rust (`ADR-0001`, `ADR-0006`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean single-pane PR aggregation across Copilot, `Claude Code`, `Codex`, and partner agents with mid-run steering.
* Reuses mature GitHub enterprise controls (branch protection, `CodeQL`, `RBAC`, `SCIM`, required human review).

### How Sharbh Outperforms or Uses It

* **Git-standard remote `Interop` only:** Interacts strictly through standard GitHub issues, PRs, and check-runs when teams already subscribe to Agent HQ—zero proprietary SDK coupling (`ADR-0001`, `ADR-0006`, `FF-ORC-002`).
* **Local-first parallel control plane (`srx-kernel` + `srx-ui`):** Delivers multi-agent orchestration, mid-run steering, comparative side-by-side worktrees, and live diffs completely offline across any forge (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Deterministic budgets + Refinery:** Enforces SQLite circuit breakers and host Resource Lease Broker caps before spawning parallel workers, merging sequentially via `srx-oracle` blind holdouts (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never tie local multi-agent orchestration to one proprietary Git forge or metered credit pool.
* Never require internet connectivity or cloud Actions minutes for parallel worktree runs.
* Never embed closed SaaS control planes inside Sharbh's `Apache-2.0` core.

---

## Primary Sources

* [GitHub Copilot Features](https://github.com/features/copilot)
* [GitHub Copilot Documentation](https://docs.github.com/en/copilot)
* [GitHub Blog: Agent HQ & Mission Control](https://github.blog)
* [GitHub Copilot Coding Agent Dossier](../github-copilot-coding-agent/README.md)

---

## Cross-References

* [GitHub Copilot Coding Agent Dossier](../github-copilot-coding-agent/README.md)
* [Claude Code Web Dossier](../claude-code-web/README.md)
* [Codex Cloud Dossier](../codex-cloud/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
