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
* **Core `gt` stack commands:** Runs `gt create`, `gt submit`, `gt sync`, and `gt restack` to slice, rebase, and publish dependent branches.
* **Cursor acquisition context:** Signed agreement with `Anysphere` (`Cursor`) in December 2025 targets outer-loop AI review and `Bugbot` convergence.
* **Diamond rebrand lineage:** Evolved the codebase-aware PR reviewer `Diamond` into `Graphite Agent` / `Chat` inside the web inbox.
* **Cloud webhook dependency:** Atomic stack merge queues rely on `GitHub` branch protection rules and `Graphite` cloud webhooks.
* **Local `srx-vcs` alternative:** Sharbh builds `jj` `ChangeId` stacking, `Refinery` merge queues, and `VerificationEnvelope` gates offline under `MIT`.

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

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Crisp `gt` stacked-branch workflow (`create`, `submit`, `sync`, `restack`), ordered web review inbox, atomic stack merge queue, and `Graphite Agent` (formerly `Diamond`). |
| **Weaknesses** | Proprietary closed `gt` CLI, GitHub-centric cloud lock-in, per-seat pricing (`Starter $20`, `Team $40`/user/mo), source-code egress, and `Anysphere`/`Cursor` vendor acquisition dependency. |
| **Opportunities** | Implement clean-room `jj` `ChangeId` stacking, automatic restacking, and local `Refinery` merge queues (`FF-VCS-001`) offline across any Git forge under `MIT`. |
| **Threats** | Non-Cursor IDE teams face roadmap lock-in to a competing vendor; offline and `Airgap-Local` repos cannot run cloud-only merge queues. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Graphite` (`gt` + Cloud)** | Proprietary (`Hobby $0`, `Starter $20`, `Team $40`/user/mo annual, Enterprise custom) | GitHub stacked PRs, review inbox, and `Graphite Agent` pre-review. | Closed CLI, cloud egress, and `Cursor`/`Anysphere` ownership. |
| **`Sharbh srx-vcs` + `Refinery`** | `MIT` (`$0` core software) | Offline `jj` `ChangeId` stacking, local `VerificationEnvelope`, and forge-agnostic queue. | Native local-first flow; optional forge adapters (`Interop`). |
| **Plain `Git` + `Jujutsu`** | Open-source VCS (`$0` software) | Zero-fee local commit history and automatic rebases. | Lack integrated AI review inbox and `VerificationEnvelope` gates. |

* **Operational TCO:** Verify live seat pricing on `graphite.dev`. Exact active developer counts, restack latency vs. `jj` `ChangeId`, and `Graphite Agent` F1 scores remain `Unmeasured` or `Undisclosed`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **High-Velocity PR Author Persona:** Slices large features into small dependent branches with `gt create` and keeps stacks green via `gt restack`.
* **Code Reviewer / Tech Lead:** Reviews dependency-ordered stacks inside one inbox after `Graphite Agent` flags logic and security risks.
* **Forge-Agnostic / Airgap Team:** Migrates off GitHub-only SaaS queues to offline `MIT` `srx-vcs` + `Refinery` with pre-push `VerificationEnvelope` checks.
* **Switching costs:** Low for raw Git branch commits; moderate for migrating cloud stack metadata, review-inbox history, and GitHub webhook queue rules.

---

## STRIDE Threat Model

| Threat | Mechanism in `Graphite` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged webhook or stolen cloud token updates stack status or merge gates. | Validate local stacks with signed `ChangeId` and `VerificationEnvelope` receipts. |
| **Tampering** | Lower-branch amend desyncs external cloud metadata from Git history. | Anchor stack topology directly to `jj` `ChangeId` and patch/AST hashes. |
| **Repudiation** | Post-push cloud comments detach verification state from local worktree edits. | Bind cached `Tier 0/1/2` checks and prompt provenance directly to each slice. |
| **Information Disclosure** | `Graphite Agent` transmits private diffs and repo context to cloud servers. | Keep pre-push verification 100% local and offline inside `srx-verify`. |
| **Denial of Service** | Cloud webhook outage stalls stack validation and team merges. | Execute `Refinery` merge queues locally with zero cloud webhook dependency. |
| **Elevation of Privilege** | Over-privileged GitHub App tokens merge or modify protected branches. | Use least-privilege optional forge adapters (`Interop`) behind local gates. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Vendor lock-in post `Cursor` acquisition** | Medium | High | Roadmap / IDE friction | Use forge-agnostic `MIT` `srx-vcs` + `Refinery` (`FF-VCS-001`). |
| **Offline / `Airgap-Local` queue blocked** | High | Medium | Webhook unreachable error | Run local pre-push stack verification inside `Refinery`. |
| **Stack metadata drift from raw Git** | Medium | Medium | `gt sync` / rebase conflict | Derive stack order from `jj` `ChangeId` with AST hash fallback. |
| **Unmeasured AI review false positives** | Low | Medium | Manual dismissal rate | Pair local deterministic `Tier 0/1/2` gates with human review. |
| **Per-seat fee growth on large teams** | Medium | Medium | Finance review | Ship zero-seat `MIT` local stacking and merge queues. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-velocity GitHub engineering teams, PR authors using `gt` stacked diffs, and tech leads managing multi-part review queues. |
| **Positioning & Messaging** | Stacked-branch `gt` CLI (`create`, `submit`, `sync`, `restack`), web review inbox, cloud merge queue, and `Graphite Agent` (formerly `Diamond`), acquired by Anysphere (`Cursor`, Dec 2025). |
| **Distribution & Acquisition Channels** | Proprietary `gt` CLI paired with `graphite.dev` GitHub App webhooks and growing `Cursor` / `Bugbot` ecosystem distribution. |
| **Pricing, Packaging & Monetization** | Proprietary commercial SaaS with Hobby (`$0` personal), Starter (`$20`/user/mo annual), Team (`$40`/user/mo annual), and Enterprise custom tiers; revenue and active counts stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up `gt` CLI adoption by GitHub developers expands into team-wide review inbox seats, cloud merge queues, and `Graphite Agent` AI PR scans. |
| **Ecosystem, Partnerships & Moats** | Polished `gt` auto-restack ergonomics, GitHub branch-protection queue hooks, `Diamond` / `Graphite Agent` code review, and Anysphere (`Cursor`) distribution backing. |
| **Retention, Expansion & Risks** | Anysphere acquisition creates competing-vendor lock-in for non-Cursor teams; per-seat fees scale across orgs, cloud queues fail `Airgap-Local`, and AI review sends private diffs off-host. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target non-Cursor orgs concerned by Anysphere lock-in, `$20-$40`/user/mo seat bills, cloud webhook outages, or off-host diff egress.
* **Migration & proof-of-value:** Move stacked branches to `MIT` `srx-vcs` (`jj` `ChangeId` plus AST hash fallback) and local `Refinery` queues (`FF-VCS-001`, `ADR-0001`, `ADR-0003`, `ADR-0006`).
* **Counter-messaging:** Bind `VerificationEnvelope` and `Tier 0/1/2` checks to local slices offline (`ADR-0004`, `ADR-0007`) with zero seat fees or closed CLI gates (`ADR-0008`).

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
