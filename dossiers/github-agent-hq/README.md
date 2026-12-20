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

* **Third-party agent routing:** Qualifying Copilot subscriptions route issues directly to Copilot coding agent, Anthropic Claude Code, OpenAI Codex, Google, xAI, and Cognition agents inside one PR feed.
* **Parallel comparative runs:** Developers can assign the same GitHub Issue to competing agents simultaneously to compare reasoning and PR diffs.
* **Mid-run steering controls:** Mission Control supports pausing, refining via chat or review comments, and restarting sessions without waiting for full run completion.
* **Enterprise governance layer:** Ties execution directly into branch protection rules, required code reviews, CodeQL checks, RBAC, SCIM, and AI Credit budgets.

---

## Core Concepts and Technical Mechanisms

* **Multi-agent PR aggregator:** Normalizes heterogeneous cloud coding agents onto standard GitHub Issues, branches, pull requests, and check-runs.
* **Cross-surface session handoff:** Moves active tasks between GitHub Mobile, web Mission Control, VS Code, Codespaces, and CLI.
* **Ephemeral cloud sandboxes:** Executes agent jobs inside GitHub Actions runners governed by organization policies and firewall rules.
* **Unified billing and admin policy:** Controls which teams access specific third-party agent vendors inside one enterprise contract.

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

---

## Architectural Trade-offs and Limitations

* **PR-centric latency:** Slow for tight local iteration compared to native worktrees and `<200 ms` `VerifyLane 0` checks.
* **Single-forge coupling:** Offers no parity for self-hosted GitLab, Gitea, Forgejo, or local `jj`/Radicle repositories.
* **Limited local model support:** Designed around cloud partner agents rather than offline `mistral.rs` weights.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean single-pane PR aggregation across Copilot, Claude Code, Codex, and partner agents with mid-run steering.
* Reuses mature GitHub enterprise controls (branch protection, CodeQL, RBAC, SCIM, required human review).

### How Sharbh Outperforms or Uses It

* **Git-standard remote `Interop` only:** Interacts strictly through standard GitHub issues, PRs, and check-runs when teams already subscribe to Agent HQ — zero proprietary SDK coupling (`ADR-0001`, `ADR-0006`, `FF-ORC-002`).
* **Local-first parallel control plane (`srx-kernel` + `srx-ui`):** Delivers multi-agent orchestration, mid-run steering, comparative side-by-side worktrees, and live diffs completely offline across any forge (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Deterministic budgets + Refinery:** Enforces SQLite circuit breakers and host Resource Lease Broker caps before spawning parallel workers, merging sequentially via `srx-oracle` blind holdouts (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never tie local multi-agent orchestration to one proprietary Git forge or metered credit pool.
* Never require internet connectivity or cloud Actions minutes for parallel worktree runs.
* Never embed closed SaaS control planes inside Sharbh's `MIT` core.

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
