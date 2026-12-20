# Graphite

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [Graphite](https://graphite.dev)
* **Access & License:** **Proprietary** commercial SaaS and closed CLI (acquired by Anysphere / Cursor in December 2025)
* **Language / Stack:** Cloud SaaS backend, `gt` CLI, GitHub-coupled web review inbox, stack-aware merge queue, and Graphite Agent (formerly Diamond)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Graphite**
<!-- srx:research:start -->
* **Verified Snapshot:** source `graphite.dev` (Cursor / Anysphere acquisition December 2025) | license `Proprietary` | CLI `gt` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `gt` creates, modifies, syncs, restacks, and submits dependent branch stacks to GitHub. |
| **TUI** | None | No dedicated full-screen terminal UI ships; terminal output stays command-driven. |
| **Desktop GUI** | Indirect | Integrates into Cursor workflows after the December 2025 acquisition; no standalone Graphite desktop binary. |
| **IDE** | Partial | Connects with editor workflows and AI agent stacks through GitHub PRs and Cursor synergy plans. |
| **Web** | Full | Hosts PR review inbox, stack visualization, merge queue dashboard, and Graphite Agent review comments. |
| **Mobile** | None | No native iOS or Android client; review relies on mobile web views or GitHub mobile. |
| **Tablet** | None | No tablet-specific workspace layout beyond responsive web views. |
| **TV** | None | No TV or wallboard client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Acquisition boundary:** Anysphere (Cursor) signed a definitive agreement to acquire Graphite in December 2025 to address the outer-loop code-review bottleneck.
* **Product rebrand:** Graphite launched its codebase-aware AI reviewer as **Diamond** and later integrated it as **Graphite Agent / Chat**.
* **Merge queue coupling:** Stack-aware validation and atomic landing depend on Graphite cloud webhooks and GitHub branch protection rules.
* **Pricing tiers:** Existing dossier baseline records Hobby (`$0` personal), Starter (`$20`/user/mo annual), Team (`$40`/user/mo annual), and Enterprise custom; verify live pricing directly on `graphite.dev`.

---

## Core Concepts and Technical Mechanisms

* **Dependent branch stacks (`gt`):** Splits large changes into small sequential branches and automatically restacks child branches after lower commits amend.
* **Stack-aware review inbox:** Groups dependent pull requests in one ordered view so reviewers inspect incremental diffs instead of large monolithic branches.
* **Atomic merge queue:** Validates dependent stack slices in order and lands only green dependency chains.
* **Outer-loop AI review (Diamond / Graphite Agent):** Scans pull requests for bugs, security risks, and logic flaws before human review, with planned convergence toward Cursor Bugbot.
* **Account-bound GitHub sync:** Coordinates branch metadata, stack topology, and review status through Graphite cloud APIs instead of pure Git commit history.

```mermaid
flowchart LR
    Dev["Local Branches (gt CLI)"] --> Restack["Auto-Restack Engine"]
    Restack --> GitHub["GitHub Pull Requests"]
    GitHub --> Inbox["Web Review Inbox"]
    GitHub --> Agent["Graphite Agent (Diamond)"]
    Inbox --> Queue["Cloud Stack Merge Queue"]
    Agent --> Queue
```

---

## Release Notes and Feature Evolution

* **December 2025 Cursor acquisition:** Anysphere (Cursor) signed a definitive agreement to acquire Graphite to solve the outer-loop code-review bottleneck.
* **Diamond rebrand:** Renamed the codebase-aware AI PR reviewer **Diamond** into **Graphite Agent / Chat** alongside the stack-aware review inbox and cloud merge queue.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Surface | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Stack creation** | `gt create` | Creates a dependent child branch atop the current branch | `srx-vcs` `ChangeId` slice |
| **Stack submission** | `gt submit` | Publishes or updates GitHub PRs for the current stack | `srx-vcs` forge adapter (`Interop`) |
| **Trunk sync & restack** | `gt sync`, `gt restack` | Pulls trunk updates and rebases dependent child branches | `jj`-style auto-restack |
| **Cloud queue & pricing** | GitHub webhooks, `Hobby $0`, `Starter $20`, `Team $40`, Enterprise | Branch protection + atomic stack landing | Local zero-fee `Refinery` queue |

---

## Developer Workflow Analysis

1. **Slice work into small branches:** Developer calls `gt create` to stack dependent features instead of opening one large PR.
2. **Amend and restack:** After modifying a lower branch, developer runs `gt restack` to rebase dependent child branches automatically.
3. **Sync trunk:** Developer runs `gt sync` to pull upstream `main` updates across local stacks.
4. **Submit and land:** Developer publishes PRs with `gt submit`, resolves Graphite Agent review notes inside the inbox, and lands green chains via the cloud merge queue.

---

## Empirical Metrics and Benchmarks

* **Adoption and revenue scale:** Exact active developer counts, PR throughput, and post-acquisition revenue figures remain `Undisclosed`.
* **Restack latency vs. `srx-vcs`:** Comparative latency on large monorepo stacks against native `jj` `ChangeId` restacking remains `Unmeasured`.
* **AI review precision and recall:** Independent head-to-head F1 scores for Graphite Agent (Diamond) versus local deterministic analyzers remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No public CVE database entries for `gt`:** Specific CVE identifiers affecting the closed-source `gt` CLI are `Undisclosed`; cloud security posture depends on Graphite SaaS controls.
* **Competing-vendor lock-in:** After Anysphere acquired Graphite, teams using non-Cursor editors or local-first ADEs face roadmap dependence on a rival proprietary vendor.
* **Closed-source CLI and account gate:** Local branch restacking requires a proprietary client binary and cloud account tied mainly to GitHub.
* **Cloud-only merge queue:** Offline developers and `Airgap-Local` repositories cannot execute stack validation or merge gating inside Graphite cloud.
* **Source-code egress:** Automated AI PR review transmits diffs and repository context to cloud services unless enterprise controls restrict processing.

---

## Architectural Trade-offs and Limitations

* **GitHub-centric topology:** Multi-forge support and pure-local VCS portability stay secondary to GitHub PR APIs.
* **Seat-based pricing model:** Per-developer monthly fees scale cost across teams for basic stack workflows that local VCS primitives handle directly.
* **Late verification loop:** Post-push PR review occurs after branch submission rather than binding attestations directly to local worktree edits.
* **No unified ADE kernel:** Graphite does not ship an editor, sandboxed agent runtime, Task DAG IR, or blind holdout verifier.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps multi-part changes small and reviewable as dependency-ordered stacks with automatic restacking.
* Pairs stack visualization, automated AI pre-review, and ordered merge-queue validation inside one inbox.

### How Sharbh Outperforms or Uses It

* **Clean-room stacking in `srx-vcs` and Refinery:** Implements stacked branch queues, automatic restacking, and priority review inboxes atop `jj` `ChangeId` (with patch and AST hash fallback on plain Git 2.x/3.0 repos) inside the local Refinery merge queue (`ADR-0001`, `ADR-0003`, `FF-VCS-001`).
* **Local-first per-slice verification:** Attaches `VerificationEnvelope` records, cached `Tier 0/1/2` checks, and edit-to-prompt provenance directly to each stack slice before any remote push (`ADR-0004`, `ADR-0007`).
* **Forge-agnostic and offline-ready:** Runs completely offline across local Git and Jujutsu repositories, pairing optionally with any Git forge without account gates or per-seat SaaS fees (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never ship a closed-source CLI or account gate for core stacking, restacking, or merge queues; Sharbh core stays pure Rust under `MIT`.
* Never lock stack topology, review queues, or workflow history to a competing IDE vendor or single Git forge.
* Never require cloud webhooks for local pre-push stack verification.

---

## Primary Sources

* [Graphite Official Site](https://graphite.dev)
* [Cursor Acquisition Announcement](https://cursor.com/blog/graphite)
* [Contrary Research: Graphite Business Breakdown](https://research.contrary.com/company/graphite)
* [SiliconANGLE: Stacked PRs and Cursor Integration](https://siliconangle.com/2025/12/19/cursor-acquires-graphite-to-accelerate-ai-code-review/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
