# Crit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** `https://github.com/tomasz-tomczyk/crit` (single Go binary, Homebrew, Nix; 1,431 GitHub stars)
* **Access & License:** **MIT**
* **Language / Stack:** **Go** local HTTP server and embedded **Web** review UI
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tomasz-tomczyk/crit` | SPDX `MIT` | release `v0.25.1` | stars `1,432` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local reviews (`crit plan.md`), installs agent hooks (`crit install`), and exports review files. |
| **TUI** | None | No native terminal UI diff viewer exists. |
| **Desktop GUI** | None | Opens the user browser instead of a native desktop window. |
| **IDE** | None | No native editor or LSP client exists. |
| **Web** | Full | Serves a GitHub-style browser UI for plans, diffs, static HTML, and proxied live apps. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet-optimized review workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Plan and doc review:** Crit renders Markdown plans and specs in a local browser with per-line inline comments.
* **Multi-VCS diff view:** Crit detects `git`, `jj`, and Sapling changes and shows syntax-highlighted diffs with round-to-round history.
* **HTML artifact preview:** Crit displays static HTML outputs and proxies live local web apps for DOM-level comments.
* **Agent feedback loop:** Crit writes browser comments to a structured local review file. The agent reads that file on its next turn.
* **Hook installers:** Commands like `crit install opencode` and `crit install cursor` wire Crit into external coding agents.
* **Forge sync:** Crit syncs review comments and replies with GitHub pull requests and GitLab merge requests.
* **Optional web share:** Users share reviews through `crit.md` or self-hosted servers for async teammate feedback.

---

## Architectural Trade-offs and Limitations

* **Browser-tab context switch:** Users leave their terminal or editor to review diffs in a separate browser tab.
* **File-based handoff latency:** Structured review files work asynchronously and lack a typed daemon event bus.
* **No unified ADE state:** Crit does not own PTY sessions, CoW worktrees, `Cedar` policies, or verification proofs.
* **Local proxy exposure:** Live-app proxy modes require careful origin limits so untrusted scripts cannot call local review endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes Crit Effective Today

* Replaces cramped terminal diff review with a clean, line-commentable local interface.
* Covers plans, multi-VCS diffs, static HTML artifacts, and live web previews inside one binary.
* Returns structured inline comments straight back to coding agents for rapid iteration.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native in-ADE review:** `srx-review` embeds inline plan, diff, and HTML comments across all eight Sharbh surfaces.
* **Typed daemon loop:** Inline review comments stream over `srxd` IPC straight into the active agent session with zero poll files.
* **First-class stacked diffs:** `srx-vcs` anchors comments to stable `ChangeId` commits so rebases preserve review threads.
* **Sandboxed artifact preview:** Sharbh isolates HTML previews and live DOM proxies inside strict origin sandboxes with `Cedar` network rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Separate browser-only UI disconnected from the editor and terminal panes.
* Unstructured text-file poll loops between review UI and agent runtime.
* Weak local proxy isolation for live HTML artifact previews.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
