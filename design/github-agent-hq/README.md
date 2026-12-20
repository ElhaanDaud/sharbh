# GitHub Agent HQ / Copilot Mission Control

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [GitHub Copilot](https://github.com/features/copilot)
* **Access & License:** **Proprietary** SaaS / IDE control plane (bundled in GitHub Copilot Pro/Pro+/Max and GitHub Enterprise tiers, metered by AI Credits and Actions minutes)
* **Language / Stack:** Proprietary GitHub cloud control plane spanning GitHub.com, VS Code, JetBrains, GitHub CLI, and GitHub Mobile; ephemeral compute on GitHub Actions runners / Codespaces
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Agent HQ / Mission Control**

---

## Core Concepts & Technical Mechanisms

* **Multi-agent PR aggregator:** Routes issues and tasks across Copilot, Claude Code, OpenAI Codex, and custom repo-configured agents (`AGENTS.md`), running ephemeral branch-isolated cloud jobs that emit standard PRs and check-runs.
* **Mission Control supervision:** Streams live logs and diffs with mid-run pause, refine, and restart controls alongside enterprise branch protection, CodeQL gating, RBAC, SCIM, and AI credit budgeting.

---

## Architectural Trade-offs & Limitations

* **Platform & billing lock-in:** Hard-coupled to GitHub-hosted repositories, Actions compute, Copilot subscriptions, and metered AI Credits.
* **Cloud-dependent & PR-centric:** Poor fit for offline local-first work, cross-repo system changes, or rapid local edit/compile/debug cycles; parallel cloud runs burn Actions minutes and credit pools rapidly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Aggregates heterogeneous agents (`AGENTS.md`, Copilot, Claude Code, Codex) into a single PR/check-run feed with mid-run pause/refine controls and GitHub enterprise CodeQL/RBAC governance.

### How Sharbh Outperforms or Uses It
* **Optional remote sync `Interop` only:** Integrates solely through standard GitHub issue/PR/check-run APIs behind `srx-sandbox` egress allowlists — never as Sharbh's primary orchestrator.
* **Local-first Task DAG IR & Refinery merge queue:** Provides pause/refine/restart supervision, `AGENTS.md` compliance, CodeQL-equivalent local Tier 0/1 checks (`ast-grep-core`, `Z3`, `srx-verify`), and sequential **Refinery** merges offline on local CoW worktrees with zero Actions-minute or credit lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory cloud SaaS control plane locking orchestration to one Git host and metered compute pool.
* Inability to run offline, coordinate cross-repo tasks locally, or use local LLM weights.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
