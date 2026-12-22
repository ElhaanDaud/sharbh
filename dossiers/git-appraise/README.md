# `git-appraise` (`google/git-appraise`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [google/git-appraise](https://github.com/google/git-appraise)
* **Access & License:** Open-source **`Apache-2.0`** (repository **archived** in 2023)
* **Language / Stack:** **Go** CLI storing distributed code-review metadata inside Git notes (`refs/notes/devtools/*`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`git-appraise`** (`google/git-appraise`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/git-appraise` | SPDX `Apache-2.0` | release `v0.7` | stars `5,332` | pushed `2023-08-12` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v0.7`, pushed `2023-08-12`, `ARCHIVED`):** Upstream reached `5,332` GitHub stars under `Apache-2.0` before Google archived the repository in 2023.
* **Server-free Git notes design:** Separated distributed review records into `refs/notes/devtools/reviews`, `discuss`, `ci`, and `analyses`.
* **Schema-versioned JSON lines:** Introduced compact single-line records with version key `"v": 0` and formal JSON schemas under `schema/` for tool interoperability.
* **CLI lifecycle completeness:** Added `request`, `list`, `show --diff`, `comment`, `accept`, `submit --merge/--rebase`, `push`, and `pull`.
* **Stagnation boundary:** No active Go security patches, Git 3.0 / SHA-256 verification, cryptographic `SSHSIG` approvals, or modern agent/oracle primitives ship upstream.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `refs/notes/devtools/*` | Git refs | Stores `reviews`, `discuss`, `ci`, and `analyses` JSON lines. | `refs/sharbh/reviews/*` anchored to rebase-stable `ChangeId` values. |
| `"v": 0` JSON schema | Record format | Single-line JSON objects under `schema/` for forward compatibility. | Versioned pure-Rust schema with `SSHSIG` signatures per record. |
| `cat_sort_uniq` | Merge driver | Auto-merges concurrent Git-notes lines during `git appraise pull`. | Deterministic CRDT / set-union merge verified inside `srx` VCS layer. |
| `--diff` | `show` flag | Prints comment threads alongside unified commit diffs. | Split AST-aware diffs across CLI, `gpui` desktop, web, mobile, and tablet. |
| `-m`, `-f`, `-l` | `comment` flags | Attaches general, file-level, or line-level comments to a commit. | `ChangeId`-anchored inline annotations surviving amends and rebases. |
| `--merge` / `--rebase` | `submit` flags | Lands accepted review branches onto the target branch. | Sequential Refinery merge queue gated by `VerificationEnvelope` proofs. |

---

## Developer Workflow Analysis

1. **Open review request:** The developer runs `git appraise request` on a branch to write a JSON record onto `refs/notes/devtools/reviews`.
2. **Sync and inspect:** Reviewers run `git appraise pull`, `list`, and `show --diff` to read comments, CI statuses, and static-analysis findings.
3. **Comment and land:** Reviewers post line notes with `comment -f -l`, approve via `accept`, and integrate with `submit --merge` or `--rebase`.
4. **Upgrade inside Sharbh:** Sharbh keeps the server-free repo-resident insight while replacing SHA-1 anchors, unsigned JSON, and CLI-only output with `ChangeId` refs, `SSHSIG` approvals, and multi-surface diff UIs.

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

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` design, server-free Git-notes portability, auto-mergeable JSON-line schema, and historical validation (`5,332` stars at `v0.7`).
* **Weaknesses:** Archived since `2023-08-12`, rebase-fragile SHA-1 anchors, unsigned plain JSON approvals, and CLI-only user experience.
* **Opportunities:** Gives Sharbh a proven zero-forge pattern to rebuild with `ChangeId` anchors, `SSHSIG` attribution, and `VerificationEnvelope` badges.
* **Threats:** Unmaintained Go code carries unpatched CVE exposure, and SHA-1 commit anchoring breaks review integrity on modern Git 3.0 / SHA-256 repos.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Plain JSON records lack cryptographic signature verification of reviewer identity. | Sign every approval and review record with `SSHSIG` keys bound to trusted identities. |
| Tampering | Note edits or force-pushes can rewrite review history without signature errors. | Verify immutable signatures and anchor records to `ChangeId` provenance chains. |
| Repudiation | Unsigned `accept` notes cannot prove which key approved a submitted commit. | Persist signed approval envelopes inside `refs/sharbh/reviews/*` and `srx-audit.db`. |
| Information Disclosure | Private discussion notes push alongside repo remotes if refspecs are mis-scoped. | Separate access policies and encrypt remote P2P review sync via `iroh`. |
| Denial of Service | Unbounded single-line JSON blobs degrade note sync at large monorepo scale. | Bound record sizes, index locally in `SQLite`, and paginate review views. |
| Elevation of Privilege | Unverified `ci` or `analyses` note records can spoof green build status. | Accept only cryptographically attested `VerificationEnvelope` receipts from `srx-oracle`. |

---

## Competitive Positioning and TCO

| Capability / Dimension | `git-appraise` (`v0.7`, archived) | SaaS Forge Pull Requests | Sharbh Native Reviews (`refs/sharbh/`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (archived) | Proprietary SaaS | Core `MIT` |
| Maintenance status | Read-only since `2023-08-12` | Active cloud service | Active first-party Rust module |
| Footprint / hosting | Zero server; Go CLI binary | Cloud forge infrastructure | Zero server; local-first `srxd` |
| Air-gap / offline mode | Offline Git remote sync | Online browser required | Full offline review and P2P sync |
| Rebase resilience | Loses SHA-1 anchor on rebase | Vendor-tracked patchsets | Native `ChangeId` thread tracking |
| Operating cost / TCO | Zero SaaS fee; high maintenance risk | Per-seat pricing + lock-in | Zero SaaS fee; `SSHSIG` verification |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Offline / air-gapped team:** Needs review threads, comments, and CI verdicts stored permanently inside the repository without SaaS forge lock-in.
* **Compliance auditor:** Needs tamper-evident `SSHSIG`-signed approvals and proof attestations tied to exact submitted changes.
* **Solo / multi-agent operator:** Needs human comments, cold-context EGM critiques, and `VerificationEnvelope` badges inside one split-diff interface.
* **Switching friction and migration:** Importing legacy `refs/notes/devtools/*` JSON blobs maps cleanly onto Sharbh's versioned `refs/sharbh/reviews/*` schema.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Lost review threads | Rebase or amend changes raw commit SHA-1 | Comments detach from active patch | High | Anchor review records to rebase-stable `ChangeId` values instead of commit SHAs. |
| Forged approval note | Unsigned JSON `accept` entry written to Git notes | Unapproved code lands on `main` | Critical | Require valid `SSHSIG` reviewer signature before Refinery merge proceeds. |
| Spoofed CI verdict | Arbitrary script appends passing JSON to `ci` ref | Broken code bypasses release checks | Critical | Require signed `srx-oracle` `VerificationEnvelope` attestation bound to tree hash. |
| Unpatched binary risk | Archived Go codebase stops receiving security fixes | Supply-chain or parser vulnerability | Medium | Supersede with maintained pure-Rust `MIT` review engine inside Sharbh. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Air-gapped, offline-first, and forge-independent engineering teams who want code-review records stored permanently inside Git repositories without SaaS lock-in. |
| **Positioning & Messaging** | Positioned `git-appraise` (`google/git-appraise`, `Apache-2.0`, `v0.7`, `5,332` stars) as server-free distributed code review inside `refs/notes/devtools/*` JSON lines. |
| **Distribution & Acquisition Channels** | Previously distributed via GitHub releases (`v0.7`, `5,332` stars), Go `git appraise` plugin installs, and a legacy `git-appraise-eclipse` IDE companion before archival in 2023. |
| **Pricing, Packaging & Monetization** | Shipped as `$0` `Apache-2.0` open-source CLI software with zero SaaS fees; commercial hosting or paid enterprise support was never offered (`Undisclosed` / `N/A`). |
| **Sales Motion & Adoption Loop** | Historical CLI workflow: run `git appraise request`, sync notes with `push`/`pull` via `cat_sort_uniq`, inspect `show --diff`, post `comment -f -l`, `accept`, and `submit`. |
| **Ecosystem, Partnerships & Moats** | Google Open Source pedigree and formal JSON schemas (`schema/`) drove early adoption, yet `2023-08-12` archival terminated ecosystem growth completely. |
| **Retention, Expansion & Risks** | Archived Go code receives zero CVE or Git 3.0 `SHA-256` updates, raw commit SHA-1 anchors break across rebases, and unsigned JSON `accept` notes lack `SSHSIG` proof. |

### Sharbh Counter-GTM Playbook

* **Archival and cryptographic-integrity wedge:** Displace `google/git-appraise` among offline and regulated teams stranded by `2023-08-12` archival, rebase-fragile SHA-1 note detachment, and unsigned plain JSON `accept` approvals.
* **`ChangeId` and `SSHSIG` migration path:** Import legacy `refs/notes/devtools/*` blobs cleanly onto pure-Rust `MIT` `refs/sharbh/reviews/*` anchored to rebase-stable `ChangeId` values and signed with `SSHSIG` (`ADR-0010`). Replicate records via `iroh` CRDTs (`ADR-0002`) and gate `Refinery` merges with `srx-oracle` `VerificationEnvelope` proofs (`specs/kernel.md`).
* **Six-surface review counter-messaging:** Preserve server-free Git storage and replace CLI-only `show --diff` output with AST-aware split diffs. Show cold-context EGM findings plus mobile, desktop, `gpui`, and `wasm32` sign-offs inside `srxd`.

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
* [CRDT ADR](../../adr/0002-crdt.md)
* [Shulini ADR](../../adr/0009-shulini.md)
* [Post-Quantum Cryptography ADR](../../adr/0010-pqc.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
