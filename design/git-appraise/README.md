# `git-appraise` (`google/git-appraise`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repository:** `https://github.com/google/git-appraise`
* **Access and License:** Open-source **`Apache-2.0`**
* **Language / Stack:** Go CLI storing distributed code-review metadata inside Git notes
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/git-appraise` | SPDX `Apache-2.0` | release `v0.7` | stars `5,332` | pushed `2023-08-12` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

`git-appraise` runs distributed code review directly inside Git without GitHub pull requests or SaaS review servers.

* **Git-notes metadata:** Stores review requests, inline comments, build status, and approvals inside `refs/notes/devtools/*`.
* **Local-first workflow:** Developers inspect comments, reply inline, and submit reviews completely offline before pushing refs.
* **Vendor-neutral hosting:** Works with any standard Git remote (self-hosted bare repo, SSH server, or forge mirror).

---

## Architectural Trade-offs and Limitations

* **SHA-1 commit churn:** Binding notes to raw commit hashes loses comment links cleanly across rebases and amends unless tracked by stable IDs.
* **CLI-only UX:** Lacks visual split diffs, AST-aware review threads, mobile approvals, or P2P live call reviews.
* **No agent-review separation:** Lacks `srx-oracle` barriers or cold-context EGM review attribution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps code-review history permanently attached to the repository, independent of hosted forge lock-in.
* Demonstrates clean JSON-in-Git-ref schemas for review comments and approvals.

### How Sharbh Outperforms or Uses It

* **`ChangeId`-anchored review refs:** Sharbh stores pure-Rust review threads, inline annotations, and `SSHSIG` approvals inside `refs/sharbh/reviews/*`, anchored to rebase-stable `ChangeId` values.
* **Five-surface review UX:** Developers triage and approve reviews across CLI, `gpui` desktop, `wasm32` web, mobile, and tablet clients backed by the same refs.
* **Human + EGM + proof verdicts:** Each review thread displays `VerificationEnvelope` badges and cold-context EGM findings side by side.

### Structural Weaknesses Sharbh Refuses to Inherit

* Rebase-fragile review comments bound solely to ephemeral commit SHA-1 values.
* CLI-only review workflows without rich diff or mobile approval surfaces.

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Surfaces Feature Spec](../../features/surfaces.md)
* [Design Directory Index](../INDEX.md)
