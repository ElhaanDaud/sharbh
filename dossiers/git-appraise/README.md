# `git-appraise` (`google/git-appraise`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [google/git-appraise](https://github.com/google/git-appraise)
* **Access & License:** Open-source **`Apache-2.0`** (repository **archived** in 2023)
* **Language / Stack:** **Go** CLI storing distributed code-review metadata inside Git notes (`refs/notes/devtools/*`)
* **Sharbh Verdict:** **`Supersede`**
* **Source Entry:** **`git-appraise`** (`google/git-appraise`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/git-appraise` | SPDX `Apache-2.0` | release `v0.7` | stars `5,332` | pushed `2023-08-12` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`git-appraise` implements distributed, server-free code review directly inside Git repositories by writing single-line JSON records into **Git notes** under `refs/notes/devtools/*`.

* **Four Git-notes namespaces:** Separates `refs/notes/devtools/reviews`, `refs/notes/devtools/discuss`, `refs/notes/devtools/ci`, and `refs/notes/devtools/analyses`.
* **Auto-mergeable JSON lines:** Writes strictly one JSON object per line with version key `"v"` (default `0`) so Git merges concurrent notes cleanly via `cat_sort_uniq`.
* **Review request records (`reviews`):** Annotates the first commit of a review branch; multiple requests sort by timestamp so the latest entry defines active status.
* **Inline discussion threads (`discuss`):** Anchors general, file-level, and line-specific human comments against the review's initial revision.
* **Build and analysis records (`ci` / `analyses`):** Stores CI pass/fail status and static-analysis findings attached to the exact tested commit hash.
* **Request & sync CLI (`request` / `push` / `pull`):** Runs `git appraise request`, `git appraise push [<remote>]`, and `git appraise pull [<remote>]` across standard SSH/HTTPS remotes.
* **Inspection CLI (`list` / `show`):** Lists open reviews and prints full comment threads plus diffs via `git appraise show --diff [<hash>]`.
* **Inline comment CLI (`comment`):** Attaches comments with `git appraise comment -m "<msg>" [-f <file> [-l <line>]] [<hash>]`.
* **Approval & submit CLI (`accept` / `submit`):** Records review sign-off and integrates approved branches via `git appraise submit --merge` or `--rebase`.
* **Formal JSON schemas (`schema/`):** Publishes structured record schemas inside the repo for external tooling and IDE bridges.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (archived) | Go subcommand plugin invoked as `git appraise <cmd>`. |
| TUI | Not shipped | Plain stdout text output; no interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Archived companion | Separate legacy `git-appraise-eclipse` plugin archived with core project. |
| Web | Not shipped | No built-in web UI or hosted forge. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI flags:** `--diff`, `-m`, `-f`, `-l`, `--merge`, and `--rebase` control review inspection, line-level comments, and landing strategy.
* **Git-notes merge strategy:** Relies on `cat_sort_uniq` configured for `refs/notes/devtools/*` during `git appraise pull`.
* **Community wrappers:** Legacy Eclipse plugin (`git-appraise-eclipse`) and small web viewers read exported JSON note blobs directly.

---

## Architecture

```mermaid
flowchart LR
    Dev["Developer CLI (git appraise)"] --> Reviews["refs/notes/devtools/reviews"]
    Dev --> Discuss["refs/notes/devtools/discuss"]
    CI["CI / Static Analyzer"] --> CIRef["refs/notes/devtools/ci & analyses"]
    Reviews --> Merge["cat_sort_uniq JSON-Line Merge"]
    Discuss --> Merge
    CIRef --> Merge
    Merge --> Remote["Standard Git Remote (push / pull)"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `v0.7` carries `5,332` GitHub stars, archived with final push `2023-08-12`.
* **Schema versioning:** Compact single-line JSON entries carry version field `"v": 0` for forward-compatible note parsing.
* **Measured runtime benchmarks:** Upstream publishes no large-monorepo ref-sync latency or note-scale memory benchmarks (`unmeasured` at >10,000 reviews).

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived and unmaintained:** Read-only since 2023 with no active Go security maintenance, Git 3.0 / SHA-256 testing, or modern forge integration.
* **SHA-1 commit churn:** Anchoring comments directly to ephemeral commit hashes loses thread bindings across rebases and amends.
* **No cryptographic review signatures:** Standard note entries lack built-in `SSHSIG` approval verification or tamper-evident reviewer identity guarantees.
* **CLI-only friction:** Lacks visual split diffs, AST-aware inline annotations, mobile approvals, or real-time P2P review sessions.
* **Zero agent/oracle separation:** Predates coding agents, offering no `VerificationEnvelope` badges, blind holdout checks, or cold-context EGM review attribution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps review history permanently inside the repository without SaaS forge lock-in.
* Clean, auto-mergeable JSON-in-Git-ref schema design (`reviews`, `discuss`, `ci`, `analyses`).

### How Sharbh Outperforms or Uses It

* **`ChangeId`-anchored signed refs (`Supersede`):** Sharbh stores pure-Rust review threads, inline annotations, and `SSHSIG`-signed approvals in `refs/sharbh/reviews/*`, anchored to rebase-stable `ChangeId` values inside its `MIT` core.
* **Multi-surface review UX:** One ref store drives CLI, `gpui` desktop, `wasm32` web, mobile, and tablet review views with visual split diffs.
* **Human + agent + proof verdicts:** Displays `VerificationEnvelope` badges and cold-context EGM review findings directly beside human threads.

### Structural Weaknesses Sharbh Refuses to Inherit

* Rebase-fragile review threads tied solely to raw commit SHA-1 hashes.
* Unsigned plain JSON approvals lacking `SSHSIG` cryptographic attribution.
* CLI-only review tooling disconnected from modern diff UIs and verification receipts.

---

## Primary Sources

* [google/git-appraise GitHub repository (archived)](https://github.com/google/git-appraise)
* [git-appraise metadata schema directory](https://github.com/google/git-appraise/tree/master/schema)
* [Google Open Source entry for git-appraise](https://opensource.google)

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Surfaces Feature Spec](../../features/surfaces.md)
* [Design Directory Index](../README.md)
