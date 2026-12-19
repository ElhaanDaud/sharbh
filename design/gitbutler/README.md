# GitButler

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** Source-available **`FSL-1.1-MIT`**
* **Language / Stack:** Rust / Tauri / Svelte
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **GitButler**

---

## Core Concepts & Technical Mechanisms

GitButler popularized the **virtual branch lanes** UX on top of standard Git repositories:

* **Concurrent lanes in one working directory:** Lets developers keep multiple independent branches active simultaneously in a single checkout rather than switching branches or stashing uncommitted work.
* **Hunk-level assignment:** Allows assigning individual file hunks (drag-and-drop) to specific virtual branch lanes, committing/pushing them separately while preserving standard Git remote interoperability.
* **Managed workspace ref:** Coordinates active virtual lanes internally over standard Git objects so remotes see ordinary branches and pull requests.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Separate **Rust / Tauri / Svelte** desktop application bundling a WebView frontend rather than integrating into a single native ADE workspace kernel.
* **Licensing & supply-chain posture:** Source-available **"Fair Source" (`FSL-1.1-MIT`)** — NOT OSI-approved open source. Contains a **non-compete restriction** barring building a competing commercial product or service; each release converts to MIT only **two years** after publication.
* **Legal & staleness trap:** Embedding GitButler crates or copying its code/schemas breaks Sharbh's strict `MIT OR Apache-2.0` clean-room boundary; consuming two-year-old MIT-converted releases means shipping stale code lacking Git 3.0/`reftable` and agentic fixes.
* **Single-checkout contention for parallel agents:** While virtual lanes help one human triage hunks, parallel coding agents running compilers, test suites, and formatters simultaneously still collide on build caches and disk state inside one working directory.
* **Verdict rationale:** Clean-room reverse-engineer virtual branch lane UX natively atop `git`/`jj` CLI in `ade-vcs` (zero FSL-1.1-MIT source copied).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Makes juggling multiple unrelated fixes inside a single repository intuitive through hunk-level virtual branch assignment and visual lane management.
* Avoids forcing developers to run manual `git stash` / `git add -p` / `git checkout` cycles for small concurrent changes.

### How Sharbh Outperforms or Uses It
* **Clean-room pure-Rust replacement inside `ade-vcs`:** Rebuilds virtual branch lane UX natively from observable behavior atop `git`/`jj` CLI and `gix 0.80.x` read paths — **zero `FSL-1.1-MIT` source code, prompts, or verbatim schemas copied**.
* **True multi-agent isolation + hunk lanes:** Pairs virtual branch lanes (for human hunk triage inside one checkout) with **CoW Git worktrees** (APFS `clonefile` / Linux `FICLONE`) and `jj` `ChangeId` commits so concurrent agents compile, test, and verify without corrupting each other's build trees or lockfiles.
* **Single-kernel ADE integration:** Connects lanes directly to `ade-daemon`, `VerificationEnvelope` checks, `Cedar` policy gates, and `DeltaDB`-style provenance links inside one `<50 MB` idle daemon instead of running a separate Tauri/WebView app.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No `FSL-1.1-MIT` non-compete license taint:** Keeps Sharbh's entire VCS layer strictly `MIT OR Apache-2.0`.
* **No standalone WebView/Tauri process duplication:** Renders diff lanes natively inside Sharbh's swappable `Ratatui` or GPU desktop clients.
* **No build-cache collisions across autonomous agents:** Never forces parallel compiler/test runs to share one mutable working directory when isolated CoW worktrees are available.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16A, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
