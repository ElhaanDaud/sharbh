# Graphite

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [Graphite](https://graphite.dev)
* **Access & License:** **Proprietary** (Cursor acq.)
* **Language / Stack:** Cloud SaaS + CLI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Graphite**

---

## Core Concepts & Technical Mechanisms

Graphite popularized stacked pull-request workflows and review queues:

* **Stacked PR CLI (`gt`):** Breaks large changes into chains of small, dependent commits/branches, restacking child branches automatically when an earlier commit in the stack is amended.
* **Web review inbox & stack-aware merge queue:** Groups related PRs visually so reviewers inspect small incremental diffs, while a merge queue validates and lands stacks atomically in dependency order.
* **Automated AI code review:** Layers cloud-hosted AI PR review comments onto GitHub-hosted stacks.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Closed-source CLI (`gt`) coupled tightly to a proprietary cloud SaaS backend.
* **Licensing & supply-chain posture:** **Proprietary** (acquired by Cursor / Anysphere). Freemium seat-based tiers (Hobby $0 personal, Starter $20/user/mo annual, Team $40/user/mo annual, Enterprise custom).
* **Vendor & forge lock-in:** Requires a Graphite account/cloud, ties workflows primarily to GitHub, and sits under a competing proprietary AI IDE vendor (Anysphere/Cursor).
* **Offline gap:** Local-first stacked review and merge orchestration cannot rely on a proprietary cloud merge queue or closed-source CLI.
* **Verdict rationale:** Clean-room reverse-engineer stacked branch workflows natively atop `jj` `ChangeId` and Refinery (zero proprietary lock-in).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Keeps multi-part changes reviewable as small, dependency-ordered PR stacks with automatic restacking when lower commits change.
* Coordinates stack-aware merge ordering and review triage in one inbox view.

### How Sharbh Outperforms or Uses It
* **Clean-room stacked workflows in `srx-vcs` + Refinery:** Implements stacked branch queues, automatic restacking, and priority review inboxes natively on top of `jj` `ChangeId` (with patch/AST hash fallback on plain Git 2.x/3.0 repos) and Sharbh's local Refinery merge queue — zero proprietary CLI or SaaS dependency.
* **Integrated agent verification per stack slice:** Attaches `VerificationEnvelope` results, `Tier 0/1/2` cached checks, and `DeltaDB`-style thread provenance to each logical change in the stack rather than relying on cloud-only post-push webhooks.
* **Forge-agnostic & offline-capable:** Works completely offline on local Git/Jujutsu repos across teams, pairing optionally with any external Git forge without seat-based lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No closed-source CLI or account gate:** Core stacking, restacking, and local merge queues run purely in open `MIT OR Apache-2.0` Rust code.
* **No competing-vendor cloud lock-in:** Keeps developer workflow history, stack topology, and review context local-first and Git/Jujutsu-portable.
* **No per-seat cloud tax for basic stacking:** Delivers stack management and review triage natively inside Sharbh's unified kernel and UI.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
