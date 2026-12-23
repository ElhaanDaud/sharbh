# Lazygit

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [jesseduffield/lazygit](https://github.com/jesseduffield/lazygit)
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) terminal UI for Git commands (`go.mod`, `github.com/cli/go-gh/v2`, `github.com/creack/pty`, `github.com/jesseduffield/lazycore`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Lazygit** (`jesseduffield/lazygit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jesseduffield/lazygit` | SPDX `MIT` | release `v0.68.0` | stars `84,624` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches TUI directly or targets specific repos/worktrees via CLI flags. |
| **TUI** | Full | Primary surface: multi-panel keyboard- and mouse-driven terminal UI for staging, rebasing, diffs, worktrees, and stash ops. |
| **Desktop GUI** | None | Terminal UI only; runs inside terminal emulators or IDE terminals. |
| **IDE** | Partial | Frequently embedded inside Neovim, Zed, and VS Code terminal panes. |
| **Web** | None | No native web surface. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Worktree-aware Go hygiene:** `go.mod` explicitly configures `ignore ./test` and `ignore ./.worktrees` for nested worktrees during formatting (`gofumpt`).
* **Retracted release hygiene:** `go.mod` uses Go's `retract v0.66.4` directive documenting a snapshot published by mistake.
* **GitHub CLI and PTY integration:** Depends on `github.com/cli/go-gh/v2` (`v2.17.1`), `github.com/creack/pty` (`v1.1.24`), and `github.com/karimkhaleel/jsonschema` for config validation.
* **Color and terminal portability:** Pulls `github.com/gookit/color` (`v1.6.3`), `github.com/lucasb-eyer/go-colorful` (`v1.4.1`), and `github.com/adrg/xdg` (`v0.5.3`).

---

## Core Concepts and Technical Mechanisms

* **Multi-panel interactive Git state machine:** Renders status, files, branches, commits, stashes, and diff preview panels simultaneously for rapid single-key operations.
* **Hunk and line-level staging:** Lets engineers stage, discard, or amend individual lines inside a diff view without editing patch files by hand.
* **Interactive rebase and fixup ergonomics:** Simplifies squashing, reordering, cherry-picking, and undo/reflog recovery via single-key shortcuts.
* **Shelling out over `git` CLI (`creack/pty`):** Drives external `git` subprocesses (`GPL-2.0`) through PTY wrappers for prompts, GPG/SSH signing, and pager output.
* **JSON-schema-validated configuration:** Validates user config files against `jsonschema` under XDG paths (`github.com/adrg/xdg`).
* **Why Sharbh supersedes it:** Sharbh builds a native pure-Rust Git review and staging TUI/GUI panel directly inside `srx-tui` and `srx-ui` (using `gix` / `srx-vcs` without wrapping a separate Go binary), giving multi-agent worktree DAG awareness, policy gates, and signed commit receipts that Lazygit lacks.

```mermaid
flowchart LR
    Work["Multi-Agent CoW Worktrees"] --> Vcs["srx-vcs + gix (Pure Rust MIT)"]
    Vcs --> Tui["srx-tui / srx-ui Review Surface"]
    Lg["lazygit v0.68.0 (Go + git PTY)"] -.->|"Supersede (UX Reference Only)"| Tui
```

---

## Release Notes and Feature Evolution

* **`v0.68.0` (`2026-12-12`, pushed `2026-12-23`, `84,623` stars, `MIT`):** Continues high-velocity maintenance on Go `1.27.0` (`go-gh/v2 v2.17.1`, `creack/pty v1.1.24`); `go.mod` retracts accidental `v0.66.4` tag.

---

## Application Settings, Keybindings, and Configuration Schema

* **Go module (`go.mod`):** `module github.com/jesseduffield/lazygit`, `go 1.27.0`, `retract v0.66.4`.
* **Key dependencies:** `dario.cat/mergo`, `adrg/xdg`, `atotto/clipboard`, `cli/go-gh/v2`, `creack/pty`, `gookit/color`, `integrii/flaggy`, `jesseduffield/generics`, `jesseduffield/lazycore`, `karimkhaleel/jsonschema`, and `lucasb-eyer/go-colorful`.
* **Linting and hygiene:** Badged with `golangci-lint` across releases and Homebrew distribution.

---

## Developer Workflow Analysis

1. **Open repository view:** Engineer launches `lazygit` inside a terminal pane to inspect dirty files, branches, and commits together.
2. **Stage granular diffs:** Stages specific lines or hunks and runs fixup/interactive rebase operations via keybindings.
3. **Sync with GitHub:** Uses `cli/go-gh/v2` helpers and external `git` subprocesses for push/PR workflows.
4. **Sharbh evolution:** Sharbh replaces manual single-repo TUI switching with unified multi-agent worktree review across TUI, Desktop GUI, and Web surfaces.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `84,623` stars on `jesseduffield/lazygit` (`MIT`), release `v0.68.0` — one of the most popular developer TUIs in the ecosystem.
* **Idle RSS / latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **External `git` subprocess surface:** Driving `git` via `creack/pty` inherits host `PATH`, pager configs, Git hooks, and credential helper behavior unless tightly scoped.
* **Clipboard and XDG exposure:** Uses `atotto/clipboard` and `adrg/xdg`; untrusted repo custom commands can execute arbitrary shell steps if confirmed hastily.
* **Single-repo mental model:** Designed primarily for one human driving one working tree, not dozens of concurrent autonomous agent worktrees.
* **User pain points:** Separate Go binary outside the editor; Go `v0.66.4` accidental release retraction; lacks native agent-receipt lineage (`srx-audit.db`) or policy-gated merge approvals.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`84,623` stars), clean `MIT` license, best-in-class hunk staging and interactive rebase UX, JSON-schema config validation, and active maintenance (`v0.68.0`).
* **Weaknesses:** Separate Go binary shelling out to `git` via PTY; single-user, single-tree workflow; no native multi-agent worktree DAG or audit receipts.
* **Opportunities:** Gives Sharbh a proven keyboard UX benchmark for pure-Rust `srx-tui` and `srx-ui` diff review and rebase panels.
* **Threats:** Fast terminal users love Lazygit muscle memory, so Sharbh must ship crisp keybindings and fast frame rendering to earn switches.

---

## Competitive Positioning and TCO

| Dimension | Lazygit (`v0.68.0`) | Sharbh `srx-tui` + `srx-vcs` (`MIT`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Separate Go binary (`go 1.27.0`) | Built-in pure-Rust ADE panel |
| Git engine | External `git` CLI via `creack/pty` | Native `gix` + optional `git` `Interop` |
| Multi-agent worktrees | Manual switching | First-class DAG across CoW worktrees |
| Policy / signing gates | Host `git` config | Fail-closed SSH sign + `srx-audit.db` |
| Verdict in Sharbh | **`Supersede`** | First-party multi-surface review |

* **Operational TCO:** Embedding Git review natively inside Sharbh removes a separate Go runtime, PTY wrapper fragility, and context switching across terminal panes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants fast single-key hunk staging, commit amending, and interactive rebase without memorizing complex `git` flags.
* **Multi-agent operator:** Wants to review, compare, sign, and merge diffs across parallel CoW worktrees in one unified view.
* **Security team:** Wants fail-closed SSH signing verification (`%G?=G`) and policy-gated hook execution rather than raw PTY prompts.
* **Switching costs:** Moderate (muscle memory around Lazygit keybindings); Sharbh lowers friction with discoverable, customizable keymaps.

---

## STRIDE Threat Model

| Category | Risk in Lazygit (`v0.68.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed `git` or `gh` binary on `PATH` | Use embedded `gix` and pinned external paths |
| **Tampering** | Untrusted repo custom command alters files | Require sandbox approval before custom hooks |
| **Repudiation** | Ad-hoc force-push / rebase loses provenance | Record every push/sign receipt in `srx-audit.db` |
| **Information Disclosure** | Pager/clipboard copies secret diff lines | Redact secret tokens before clipboard copy |
| **Denial of Service** | Massive generated diff stalls PTY pager | Stream bounded diffs with virtual scrolling |
| **Elevation of Privilege** | Repo git config invokes arbitrary `core.pager` | Sanitize repo git configs on untrusted repos |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Accidental release tag (`v0.66.4` class) | Broken user upgrades | Low | Release tag checks | Use `cargo xtask release prepare` + signed tags |
| Untrusted repo `core.pager` executes code | Arbitrary execution | High | Config sanitizer | Ignore unsafe repo-local git config keys |
| User force-pushes `main` from TUI | Lost shared commits | High | Protected-branch guard | Block force-push on `main` by default |
| Large diff stalls terminal UI | Frozen review pane | Low | Frame-time metric | Virtualize diff viewport in `srx-tui` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first software engineers, Vim/Neovim users, and developers seeking fast keyboard-driven Git staging, rebasing, and diff review. |
| **Positioning & Messaging** | Markets a simple, approachable terminal UI for Git commands (`jesseduffield/lazygit`, `v0.68.0`) that tames complex rebase and hunk operations. |
| **Distribution & Acquisition Channels** | Distributed via `jesseduffield/lazygit` (`84,623` stars, `v0.68.0`), Homebrew, OS package managers, GitHub Releases, and Neovim/IDE wrappers. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI/TUI (`$0`) with maintainer sponsor banners in README (referencing Subble). Commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral bottom-up PLG adoption fueled by visual GIF demos, Neovim/editor integrations, and instant productivity gains over raw `git` CLI flags. |
| **Ecosystem, Partnerships & Moats** | Deep developer muscle memory (`84,623` stars), JSON-schema configs, `cli/go-gh/v2` hooks, and rich interactive rebase workflows. |
| **Retention, Expansion & Risks** | Designed for one human and one working tree; struggles to coordinate dozens of concurrent autonomous agent worktrees, audit trails, or policy gates. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Match Lazygit's fast hunk-staging and interactive-rebase keyboard ergonomics natively inside `srx-tui` and `srx-ui` while adding multi-agent worktree DAG review.
* **Migration path to pure-Rust `MIT` Sharbh:** Replace external Go + `creack/pty` `git` wrappers with built-in pure-Rust `gix`/`srx-vcs`, keeping external `git` strictly optional `Interop`.
* **Auditability & governance counter-messaging:** Add protected-branch force-push blocks, SSH-signature checks, and immutable receipts inside `srx-audit.db` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Lazygit Effective Today

* Makes complex Git workflows (line staging, fixups, interactive rebase, reflog undo) effortless inside one keyboard-first TUI (`84,623` stars, `MIT`, `v0.68.0`).

### How Sharbh Outperforms or Uses It

* **Native pure-Rust Git panel:** Builds hunk staging, rebase, and diff review directly inside `srx-tui` and `srx-ui` over `gix`/`srx-vcs` with zero separate Go binary.
* **Multi-agent worktree DAG:** Lets operators inspect and promote patches across dozens of parallel CoW worktrees from one screen.
* **Fail-closed Git safety:** Sanitizes untrusted repo configs (`core.pager`), blocks force-push on protected branches, and records SSH-signed receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Driving interactive Git operations exclusively through external `creack/pty` shell wrappers.
* Limiting VCS review UX to a single working tree with zero agent lineage.
* Exposing unsafe repo-local Git config execution during diff inspection.

---

## Primary Sources

* [jesseduffield/lazygit Repository (MIT)](https://github.com/jesseduffield/lazygit)
* [Lazygit `go.mod`](https://github.com/jesseduffield/lazygit/blob/master/go.mod)
* [Lazygit `v0.68.0` Release](https://github.com/jesseduffield/lazygit/releases/tag/v0.68.0)

---

## Cross-References

* [GitButler Dossier](../gitbutler/README.md)
* [Worktrunk Dossier](../worktrunk/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
