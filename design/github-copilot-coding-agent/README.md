# GitHub Copilot Coding Agent

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [GitHub Copilot Coding Agent](https://docs.github.com/en/copilot)
* **Access & License:** **Proprietary** GitHub service *(GA since 2025, expanded 2026)*
* **Language / Stack:** Ephemeral **GitHub Actions** runners (Ubuntu Linux default; optional larger/self-hosted/Windows runners) or custom registered Linux host (`copilotd`) *(internal harness language unverified)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Copilot Coding Agent**

---

## Core Concepts & Technical Mechanisms

GitHub Copilot Coding Agent executes issue- and PR-triggered background tasks inside fresh ephemeral GitHub Actions runners destroyed after each run.

* **Restricted Branch & Approval Gates:** Pushes exclusively to `copilot/*` draft PR branches, requires human approval before CI workflows execute on agent commits, enforces firewall allowlists, and records co-authored commit audit trails.
* **Setup Configuration:** Uses `.github/copilot-setup-steps.yml` to prepare repository dependencies before task execution.

---

## Architectural Trade-offs & Limitations

* **GitHub & Actions lock-in:** Tightly coupled to GitHub repositories, Actions compute minutes, and Copilot licensing.
* **Ephemeral setup boundary & no local desktop mode:** VM mutations made during setup steps outside the repo do not persist into the runtime sandbox; no local-first offline desktop execution parity.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reuses existing CI runner governance, firewall allowlists, draft-PR branch restrictions (`copilot/*`), and human approval gates before running downstream CI.
* Destroys ephemeral compute immediately after task completion.

### How Sharbh Outperforms or Uses It
* **Git-standard `Interop` bridge only:** Sharbh interacts purely via standard GitHub issue/PR workflows when teams already use Copilot Coding Agent—zero coupling between ADE internals and Actions runners.
* **Local-first ephemeral worktree waves:** Sharbh executes equivalent disposable-worker PR tasks locally (CoW worktrees + `srx-sandbox` + Refinery queue + `VerificationEnvelope` gates) and bursts optionally to self-hosted K8s/Argo/Tekton via `srx-cluster`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Vendor lock-in to GitHub Actions runners and proprietary Copilot orchestration.
* Lack of interactive local iteration, sub-second editing, or offline execution.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
