# Crit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [tomasz-tomczyk/crit](https://github.com/tomasz-tomczyk/crit)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** single binary HTTP server, embedded **Web** review UI, multi-VCS (`git`, `jj`, Sapling)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`crit`** (`tomasz-tomczyk/crit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tomasz-tomczyk/crit` | SPDX `MIT` | release `v0.25.1` | stars `1,445` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local reviews (`crit plan.md`), installs hooks (`crit install opencode`, `crit install cursor`), and exports review files. |
| **TUI** | None | No native terminal UI diff viewer exists. |
| **Desktop GUI** | None | Opens the user browser instead of a native desktop window. |
| **IDE** | None | No native editor or LSP client exists. |
| **Web** | Full | Serves a GitHub-style local browser UI for plans, diffs, static HTML, and proxied live apps. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet-optimized review workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels:** Distributed as a single Go binary via Homebrew and Nix.
* **Agent hook installers:** Runs `crit install opencode` and `crit install cursor` (plus related adapters) to wire structured review loops.
* **Live-app DOM proxy:** Proxies local web apps through Crit so reviewers attach DOM-level inline comments directly.
* **Optional web share:** Shares async reviews via `crit.md` or self-hosted server deployments.

---

## Core Concepts & Technical Mechanisms

Crit (`tomasz-tomczyk/crit`) is an `MIT` single-binary Go review server (`1,432` stars) delivering GitHub-style local browser review across Markdown plans, multi-VCS diffs (`git`, `jj`, Sapling), static HTML artifacts, and proxied live web apps.

* **Plan and doc inline review:** Renders Markdown plans and specs locally with per-line comment threads and approval state.
* **Multi-VCS diff viewer:** Detects `git`, `jj`, and `Sapling` changes automatically with syntax highlighting and round-to-round history.
* **Static HTML artifact preview:** Displays generated HTML reports and prototypes inside the review UI.
* **Proxied live-app comments:** Proxies local running web apps so humans drop DOM-level comments straight onto UI elements.
* **Structured review file handoff:** Writes inline browser comments into a structured local file for the agent to read next turn.
* **Agent hook installers:** Provides `crit install opencode` and `crit install cursor` for fast integration into external CLIs.
* **GitHub and GitLab forge sync:** Syncs review threads and replies back to GitHub pull requests and GitLab merge requests.
* **Optional `crit.md` share:** Shares async reviews via `crit.md` or self-hosted servers for teammate feedback.
* **Browser-tab context switch:** Pulls developers out of terminals and editors into separate browser tabs for every review round.
* **File-poll & proxy-origin limits:** Relies on unstructured poll files rather than daemon IPC and requires strict origin isolation around live DOM proxies.

```mermaid
flowchart LR
    Agent["Agent CLI (crit install opencode / cursor)"] --> File["Structured Local Review File"]
    Crit["Crit Go Server (Single Binary)"] --> UI["Browser UI (Plans / git-jj-Sapling Diffs / HTML / Live Proxy)"]
    UI --> File
    Crit --> Forge["GitHub PR / GitLab MR / crit.md"]
    Sharbh["Sharbh srx-review (In-ADE 8 Surfaces + Typed srxd IPC + ChangeId + Cedar)"] -.supersedes.-> Crit
```

---

## Release Notes and Feature Evolution

* **`v0.25.1` (verified `2026-12-20`, `1,432` stars):** Active `MIT` release supporting `git`, `jj`, Sapling, DOM-level live proxy comments, and forge sync.
* **Active cadence:** Pushed `2026-12-19`, reflecting rapid iteration on agent review ergonomics.
* **Packaging:** Ships via Homebrew, Nix, and single Go binary releases.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `crit plan.md` | CLI | Opens inline browser plan review | Native `srx-review` across 8 surfaces |
| `crit install opencode` / `cursor` | CLI | Wires external agent review hooks | Zero-setup in-daemon `srxd` loop |
| Multi-VCS detector | Diffs | Supports `git`, `jj`, and `Sapling` | `srx-vcs` `ChangeId`-anchored threads |
| Live DOM proxy | Web UI | Comments on proxied local web app | Origin-sandboxed preview + `Cedar` |
| Forge sync | Collab | GitHub PR / GitLab MR threads | Bidirectional `srx-review` forge sync |
| `crit.md` / self-host | Share | Async teammate review links | Encrypted `iroh` CRDT `srx-share` |

---

## Developer Workflow Analysis

1. **Review launch:** Developer runs `crit plan.md` (or hook fires after edits) to open the GitHub-style local browser UI.
2. **Inline critique:** Reviewer leaves line comments on plans, `git`/`jj`/Sapling diffs, HTML artifacts, or proxied live DOM elements.
3. **File handoff:** Crit writes structured comments to disk; the external agent reads the file next turn and applies fixes across rounds.
4. **Sharbh upgrade:** `srx-review` embeds inline comments directly inside every Sharbh surface, streams typed events over `srxd` IPC with zero poll files, anchors threads to stable `ChangeId` commits across rebases, and isolates HTML/DOM previews under `Cedar` (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,432` GitHub stars on `tomasz-tomczyk/crit`, release `v0.25.1`, pushed `2026-12-19`, SPDX `MIT`.
* **VCS coverage:** Supports `3` named VCS backends (`git`, `jj`, `Sapling`).
* **Server RSS and startup time:** Exact single Go binary memory usage remains `Unmeasured`.
* **Live-proxy overhead:** Round-trip latency for proxied DOM comment overlays remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Local-first default:** Core plan and diff review runs locally inside one auditable `MIT` Go binary.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `tomasz-tomczyk/crit` `v0.25.1` as of `2026-12-20`.
* **Live-proxy origin exposure (pain point):** Proxying local web apps next to the review API requires strict origin isolation so hostile scripts cannot forge comments or approvals.
* **Browser context switch (pain point):** Leaving editors and SSH terminals for browser tabs slows tight iterative review loops.
* **Unstructured poll-file latency (pain point):** File-based handoff lacks typed daemon events, cancellation, or live cursor sync.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` single Go binary (`1,432` stars, `v0.25.1`); covers plans, `git`/`jj`/Sapling diffs, HTML artifacts, and live DOM comments; round-to-round history; GitHub/GitLab sync. |
| **Weaknesses** | Browser-only UI (no TUI, Desktop, IDE, Mobile, Tablet, or TV); file-based agent handoff lacks typed daemon IPC; disconnected from PTYs, CoW worktrees, and `Cedar` policies; proxy origin risk. |
| **Opportunities** | Delivering line-commentable plans, HTML previews, and DOM comments natively inside `srx-review` with `ChangeId`-anchored threads and strict origin sandboxes. |
| **Threats** | Untrusted HTML/JS inside live-app proxies exploiting weak origin boundaries; native ADEs absorbing inline plan/diff review directly. |

### Strategic Takeaways

* **SO:** Anchor inline comments on plans, diffs, static HTML, and live DOM previews to stable `ChangeId` commits inside `srx-review`.
* **WO:** Stream review comments straight into active agents over typed `srxd` IPC, eliminating disk poll files.
* **ST:** Isolate HTML artifact and live DOM previews inside strict origin sandboxes governed by `Cedar` network rules.
* **WT:** Never force developers out of terminals or editors into an isolated browser tab for every review round.

---

## Competitive Positioning and TCO

| Dimension | `Crit` (`v0.25.1`) | `Plannotator` (`v0.29.47`) | `Sharbh` (`srx-review` + `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **VCS Support** | `git`, `jj`, `Sapling` | `git`, `jj`, PRs | Native `ChangeId` + `git`/`jj` | Rebase-stable threads |
| **HTML / DOM Preview** | Built-in + live proxy | HTML annotations | Origin-sandboxed `Cedar` preview | Safe DOM comments |
| **Agent Handoff** | Disk review file | Ephemeral HTTP IPC | Typed `srxd` event bus | Zero poll files |
| **Surfaces** | CLI + Web | Web + partial TUI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Eight-row parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Engineer** | Drop inline comments on live web previews. | Browser proxy lacks `Cedar` origin bounds. | Low; standard DOM preview. | Sandboxed preview + `srx-review`. |
| **Stacked-Diff Author** | Preserve review threads across `jj`/`git` rebases. | External browser tab detached from IDE. | Low; Git/`jj` compatible. | Native `ChangeId`-anchored threads. |
| **CLI Agent User** | Send crisp line feedback without copy-pasting. | File-based poll handoff adds lag. | Zero; typed daemon IPC. | Instant `srxd` feedback stream. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Proxied web app submits forged review comment. | Local HTTP routing separation. | Strict origin sandbox + `SO_PEERCRED`/token auth. |
| **Tampering** | Agent rewrites review file to hide objections. | Local file writes by server. | Store review threads inside `srx-audit.db` / CRDT. |
| **Repudiation** | Disputed approval between GitHub PR and local UI. | Forge sync threads. | Signed decision records linked to `ChangeId`. |
| **Information Disclosure** | `crit.md` share exposes private architecture plan. | Optional opt-in sharing. | Peer-encrypted `iroh` CRDT `srx-share`. |
| **Denial of Service** | Large HTML artifact or diff freezes browser UI. | Static rendering limits. | Virtualized diffs + bounded preview workers. |
| **Elevation of Privilege** | Script inside preview accesses local review endpoints. | Browser CORS/origin config. | Fail-closed CSP + `Cedar` egress rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **XSS inside HTML/live DOM proxy** | High | Medium | Forged approval or local read | CSP violation | Separate sandboxed origin with fail-closed `Cedar`. |
| **Rebase orphans inline comment line** | Medium | High | Reviewer loses thread context | Line mismatch | Anchor threads to `ChangeId` + AST span. |
| **Agent misses updated review file** | Low | Medium | Extra turn wasted | Stale round | Push typed event immediately over `srxd` IPC. |
| **Forge token expires mid-PR sync** | Low | Medium | Sync stalls temporarily | HTTP `401` | Local-first queue retries after keychain refresh. |
| **No TUI access over SSH session** | Low | High | Remote dev cannot review | Surface gap | Full `Ratatui` `srx-review` diff view over SSH. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo CLI agent users, stacked-diff authors (`git`, `jj`, Sapling), and frontend engineers review AI-generated plans and live web prototypes locally. Individual developers adopt it without team procurement. |
| **Positioning & Messaging** | Crit positions itself as a GitHub-style local browser review UI in one lightweight `MIT` Go binary. Messaging emphasizes clean inline comments across Markdown plans, multi-VCS diffs, static HTML, and proxied live web apps. |
| **Distribution & Acquisition Channels** | Distribution runs through `tomasz-tomczyk/crit` (`MIT`, `1,445` stars, `v0.25.1`), Homebrew, Nix, and `crit.md` async shares. Built-in `crit install opencode` and `crit install cursor` commands capture active AI agent users. |
| **Pricing, Packaging & Monetization** | Ships completely free under `MIT` as a single self-hosted Go binary with `$0` subscription tiers. Commercial SaaS or enterprise support pricing is absent (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developers launch `crit plan.md` or wire an agent hook to review diffs in browser tabs and write structured feedback files back to disk. GitHub PR and GitLab MR sync extends usage into team reviews. |
| **Ecosystem, Partnerships & Moats** | Three-VCS support (`git`, `jj`, Sapling), round-to-round diff history, and DOM-level live proxy comments set Crit apart from plain terminal diff tools. Zero-config `opencode` and `cursor` installers drive sticky review habits. |
| **Retention, Expansion & Risks** | Retention relies on local review ergonomics and multi-VCS support. Risks include detached browser tab switching, zero `Ratatui` TUI over SSH, poll-file agent handoffs, rebase-orphaned comments, and weak live-proxy origin isolation. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win SSH/TUI developers, `jj`/`git` stacked-diff authors, and security-conscious frontend teams frustrated by browser context switches, poll-file lag, and unisolated DOM proxies.
* **Migration & proof-of-value motion:** Replace `crit install` hooks with native `srx-review` across all eight surfaces (`ADR-0001`), and stream typed inline comments directly over `srxd` IPC with `ChangeId`-anchored threads (`srx-vcs`), `Ratatui` TUI diffs, and `Cedar`-sandboxed HTML/DOM previews.
* **Counter-messaging:** Keep every capability of Crit (plans, multi-VCS diffs, HTML artifacts, live DOM critique, forge sync) inside one unified `MIT` Rust ADE with zero browser detours, zero poll files, and `iroh`-encrypted `srx-share` collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes Crit Effective Today

* Replaces cramped terminal diffs with clean, line-commentable local review (`1,432` stars, `MIT`).
* Covers plans, multi-VCS diffs (`git`, `jj`, `Sapling`), static HTML artifacts, and live DOM proxies in one Go binary.
* Syncs review comments back to GitHub PRs, GitLab MRs, and local agent hooks cleanly.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native in-ADE review (`srx-review`):** Embeds inline plan, diff, HTML, and DOM comments across all eight Sharbh surfaces with zero browser context switching (`ADR-0001`).
* **Typed `srxd` daemon loop:** Streams inline feedback straight into active agent sessions with zero poll files while anchoring threads to rebase-stable `ChangeId` commits (`srx-vcs`).
* **Sandboxed artifact preview:** Isolates HTML previews and live DOM proxies behind strict origin sandboxes and `Cedar` network rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Separate browser-only UI disconnected from editor and terminal panes.
* Unstructured text-file poll loops between review UI and agent runtime.
* Weak local proxy isolation for live HTML artifact previews.

---

## Primary Sources

* [tomasz-tomczyk/crit GitHub repository](https://github.com/tomasz-tomczyk/crit)
* [Crit Releases (`v0.25.1`)](https://github.com/tomasz-tomczyk/crit/releases)
* [Crit Documentation](https://crit.md/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
