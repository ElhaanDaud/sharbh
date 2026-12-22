# Doom Emacs (`doomemacs/core`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source / Distribution:** [doomemacs/core](https://github.com/doomemacs/core) (renamed from `doomemacs/doomemacs`)
* **Access & License:** **MIT** configuration framework atop **GNU Emacs (`GPL-3.0-or-later`)** — clean-room UX reference only; zero `GPL-3.0` Emacs or Elisp code copied
* **Language / Stack:** Emacs Lisp modules, `Evil` modal layer, `Magit`, `Org-mode` / `Org-roam`, `Vertico` / `Consult` narrowing, and declarative `doom` CLI (`doom sync`, `doom doctor`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Doom Emacs (`doomemacs/core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `doomemacs/core` | SPDX `MIT` | release `v2.2.4` | stars `22,874` | pushed `2026-12-12` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Doom Emacs (`v2.2.4`, `doomemacs/core`) sets a high bar for cohesive keyboard-driven ergonomics across editing, Git operations, knowledge management, and declarative setup diagnostics.

* **Mnemonic `SPC` leader taxonomy:** Organizes files, buffers, Git, projects, search, windows, and tasks under consistent single-letter prefixes.
* **`Evil` modal editing:** Combines full Vim modal states (normal, insert, visual, operator-pending) with project-scoped workspaces and rapid window movement.
* **`Magit`-class Git interface:** Provides instant status views, hunk-level and line-level staging, interactive rebase, commit amend, and reflog undo from keyboard shortcuts.
* **`Org-mode` and `Org-roam`:** Unifies plain-text outliners, executable code blocks, agenda tasks, backlinks, and personal knowledge graphs inside Git.
* **`Vertico` + `Consult` narrowing:** Filters buffers, symbols, ripgrep hits, and commands incrementally inside one responsive minibuffer with live previews.
* **Declarative `doom sync`:** Reads private `init.el` and `packages.el` to install missing packages, prune orphans, and regenerate autoload caches (`doom sync --env` snapshots shell `PATH`).
* **Diagnostic `doom doctor`:** Scans system dependencies (`ripgrep`, `fd`), compiled bytecode, and misconfigured modules with actionable repair hints.
* **Lazy module activation:** Defers heavy language servers, `Magit` buffers, and `Org` capture hooks until invoked to keep startup crisp.
* **Project workspace isolation:** Scopes open buffers, terminal sessions, and window layouts cleanly per repository via `+workspaces`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `bin/doom` manages `install`, `sync`, `sync --env`, `upgrade`, `doctor`, and `build`. |
| TUI | Full | Runs inside terminal emulators and SSH sessions via `emacs -nw`. |
| Desktop GUI | Full | Native macOS/Linux GNU Emacs GUI frames (`pgtk` / NS / X11). |
| IDE | Full | Complete modal editor, LSP, DAP, `Magit`, `Org-mode`, and project runner ecosystem. |
| Web | None | No native browser IDE frontend. |
| Mobile | None | No official mobile client. |
| Tablet | None | No official tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Shell env snapshot:** `doom sync --env` captures terminal `PATH` and env vars into an Emacs startup snapshot so GUI launches match shell tooling.
* **Dependency health check:** `bin/doom doctor` validates external binaries (`ripgrep`, `fd`, git, compilers), fonts, and module prerequisites.
* **Module flag syntax:** `init.el` toggles curated capabilities via `+pretty`, `+lsp`, `+tree-sitter`, and `+roam2` flags declaratively.
* **Repo rename:** Upstream renamed `doomemacs/doomemacs` to `doomemacs/core` alongside modularization efforts.
* **Package pin lock:** `packages.el` accepts `:pin "<sha>"` overrides to freeze fragile Emacs Lisp dependencies between `doom sync` runs.
* **Module CLI inspection:** `bin/doom env` regenerates environment snapshots independently whenever shell toolchains or `PATH` entries change.
* **Autoload cache compilation:** `doom sync` rebuilds autoloads and native-comp caches to keep startup latency low across large Emacs Lisp module sets.
* **Upgrade rollback note:** `bin/doom upgrade` tracks pinned straight.el commits cleanly so broken upstream updates revert without manual bisecting.

---

## Architecture

```mermaid
flowchart LR
  User["Keyboard-First Developer"] --> UI["srx-ui / srx-tui (SPC Leader + Evil Modal)"]
  UI --> VCS["srx-vcs (Magit-Class Hunk/Line Staging + ChangeId)"]
  UI --> Docs["refs/sharbh/docs/* (Markdown + loro CRDT + Backlinks)"]
  UI --> CLI["srx sync / srx doctor (Pure-Rust Declarative Checks)"]
  Docs --> Exec["Typed Executable Blocks (No GPL Emacs / Elisp)"]
```

* Rebuilding the cohesive `SPC` + `Magit` + `Org` + `doctor` ergonomics in pure Rust (`MIT`) sheds both `GPL-3.0-or-later` copyleft and single-threaded Elisp GC pauses.

---

## Release Notes and Evolution

* **Release snapshot (`v2.2.4`, pushed `2026-12-12`):** `doomemacs/core` (`22,871` stars, `MIT` config framework atop `GPL-3.0-or-later` GNU Emacs) renamed from `doomemacs/doomemacs` during modularization.
* **Declarative CLI tooling:** Ships `bin/doom` supporting `install`, `sync`, `sync --env`, `env`, `upgrade`, `doctor`, and `build`.
* **Pinning and startup speed:** `packages.el` supports `:pin "<sha>"` locks while `doom sync` rebuilds autoloads and native-compilation caches.
* **Release-history note:** Detailed per-tag changelog entries before `v2.2.4` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Command / File / Module | Scope | Behavior | Sharbh Mapping (`srx-*`) |
| --- | --- | --- | --- |
| `SPC` leader + `Evil` | Keymap | Mnemonic prefix + Vim modal states | `srx-ui` / `srx-tui` (`ADR-0001`) |
| `Magit` | Git UI | Hunk/line stage, rebase, amend, reflog | Pure-Rust `srx-vcs` diff view |
| `Org-mode` / `Org-roam` | Docs / PKM | Outliners, runbooks, agenda, backlinks | `refs/sharbh/docs/*` + `loro` CRDT |
| `Vertico` / `Consult` | Narrowing | Live buffer, symbol, grep filtering | Native fuzzy picker (`srx-ui`) |
| `init.el` (`+lsp`, `+roam2`, `+pretty`) | Modules | Declarative feature toggles | Typed `.srx/` module flags |
| `packages.el` (`:pin "<sha>"`) | Pinning | Freezes Lisp dependency commits | Exact Cargo / worker lock |
| `bin/doom sync --env` | Env snapshot | Captures shell `PATH` for GUI launches | Native `srx sync` |
| `bin/doom doctor` | Diagnostics | Audits `ripgrep`, `fd`, git, fonts | Pure-Rust `srx doctor` |

* **License note:** `doomemacs/core` is `MIT`, while host **GNU Emacs** is `GPL-3.0-or-later`; Sharbh copies zero Emacs or Elisp code.

---

## Developer Workflow Analysis

1. **Declare and sync:** A developer edits `init.el` (`+lsp`, `+tree-sitter`, `+roam2`) and `packages.el`, then runs `bin/doom sync --env` to install packages and snapshot `PATH`.
2. **Verify host health:** Running `bin/doom doctor` flags missing `ripgrep`, `fd`, git, fonts, or stale bytecode caches.
3. **Navigate by mnemonic keys:** Pressing `SPC` opens predictable prefixes across files, buffers, projects, windows, search, and tasks using `Evil` motions and `Vertico`/`Consult`.
4. **Stage Git hunks:** `Magit` delivers keyboard-first hunk/line staging, amend, interactive rebase, and reflog undo.
5. **Maintain knowledge and upgrades:** Developers link notes in `Org-mode`/`Org-roam` and run `bin/doom upgrade` with `:pin` rollback safety.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,871` GitHub stars, release `v2.2.4`, pushed `2026-12-12`, SPDX license `MIT` (`doomemacs/core`, config framework over `GPL-3.0-or-later` GNU Emacs).
* **Ecosystem breadth:** Bundles curated modules spanning dozens of languages, `Evil`, `Magit`, `Org-mode`, `Vertico`, and `Consult`.
* **Benchmark note:** Sharbh contains no measured large-diff rendering latency comparison between `Magit` (Elisp) and `srx-vcs` (pure Rust).

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0-or-later` host runtime:** GNU Emacs copyleft bars linking, embedding, or bundling Emacs/Elisp inside Sharbh's `MIT` pure-Rust core.
* **Single-threaded Elisp GC freezes:** Huge files, chatty LSP servers, and massive Git diffs stall the single-threaded Emacs display loop.
* **Heavy startup and native-comp maintenance:** Managing GNU Emacs builds, native-compilation caches, and large Lisp dependency trees adds recurring upkeep.
* **Unsandboxed Elisp execution:** Installed packages execute arbitrary Lisp code with full host filesystem and network authority.
* **No agentic control plane:** Ships zero `WASI 0.3` sandboxes, `Cedar` policies, blind holdouts, or P2P artifact swarming.

---

## SWOT Analysis

* **Strengths:** Cohesive `SPC` + `Evil` + `Magit` + `Org-mode` + `doom doctor` UX, declarative `init.el` flags, and `22,871` stars (`MIT` config framework).
* **Weaknesses:** `GPL-3.0-or-later` GNU Emacs host copyleft, single-threaded Elisp GC pauses on huge diffs/files, unsandboxed Lisp extensions, and zero agentic control plane.
* **Opportunities:** Clean-room Rust rebuilds capture its ergonomic cohesion inside `srx-ui`, `srx-tui`, `srx-editor`, and `srx-vcs` (`ADR-0001`, `ADR-0004`).
* **Threats:** Complex native-comp builds and large Lisp dependency trees create recurring upgrade friction.

---

## Competitive Positioning and TCO

| Dimension | Doom Emacs (`v2.2.4`) | Sharbh `srx-editor` / `srx-vcs` Target |
| --- | --- | --- |
| Host runtime license | `GPL-3.0-or-later` (GNU Emacs) | Clean-room `MIT` pure Rust |
| UI threading | Single-threaded Elisp + GC | Async Rust + `ropey` (`ADR-0004`) |
| Git staging UX | `Magit` (TUI + GUI) | `srx-vcs` across CLI/GUI/Web/Tablet |
| Docs / runbooks | `Org-mode` / `Org-roam` | `refs/sharbh/docs/*` + `loro` CRDT |
| Extension trust | Unsandboxed Elisp | `WASI 0.3` + `Cedar` policy |
| Agent control | None built-in | Task DAGs + `srx-oracle` holdouts |

* **Compliance and maintenance TCO:** Removing `GPL-3.0-or-later` Emacs and native-comp upkeep yields a single permissive multi-surface binary.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Keyboard-first engineer:** Wants `SPC` mnemonic menus, `Evil` motions, and `Magit`-grade hunk/line staging without hand-rolling configs.
* **Knowledge-focused team:** Wants plain-text Git-backed notes, backlinks, and executable runbooks alongside source code.
* **Compliance engineer:** Wants `MIT` tooling free of `GPL-3.0` runtimes and unsandboxed Lisp extensions.
* **Switching costs:** Medium for entrenched `Org-mode`/Elisp users; Sharbh eases migration via plain-text Markdown runbooks, `SPC` leader maps, and Vim-style modal bindings.

---

## STRIDE Threat Model

| Category | Risk in Doom Emacs (`v2.2.4`) | Mitigation in Sharbh (`srx-editor`) |
| --- | --- | --- |
| **Spoofing** | Unpinned package repo swapped upstream | Exact lockfiles + Sigstore verification |
| **Tampering** | Unsandboxed Elisp alters dotfiles or code | `WASI 0.3` + `Cedar` capability boundary |
| **Repudiation** | Unaudited executable `Org` code blocks | Log runbook block execution in `srx-audit.db` |
| **Information Disclosure** | `doom sync --env` captures sensitive env vars | Explicit allowlisted env forwarding |
| **Denial of Service** | Giant diff freezes single-threaded Elisp GC | Incremental `ropey` + async workers (`ADR-0004`) |
| **Elevation of Privilege** | Installed Lisp package holds full host access | Default-deny sandbox isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Large Git diff triggers GC stall | Frozen editor UI | High | Frame-time spike | Incremental pure-Rust `srx-vcs` renderer |
| Unpinned package breaks boot | Unusable editor startup | Medium | `bin/doom doctor` / boot error | Exact version-locked compiled workers |
| `GPL-3.0` code accidentally copied | License contamination | High | Clean-room / CI audit | Zero Emacs/Elisp source reuse |
| Stale shell `PATH` in GUI app | LSP / tools not found | Low | `doctor` missing binary | Explicit env snapshot + `srx doctor` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets keyboard-first systems engineers, Vim/Emacs veterans, and plain-text knowledge builders who prize mnemonic `SPC` menus, `Magit`, and `Org-mode`. |
| **Positioning & Messaging** | Positions `doomemacs/core` (`v2.2.4`) as a fast, opinionated `MIT` framework that turns GNU Emacs into a cohesive modal IDE and PKM suite. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`doomemacs/core`, `22,874` stars, renamed from `doomemacs/doomemacs`), `bin/doom` install scripts, `docs.doomemacs.org`, and community configs. |
| **Pricing, Packaging & Monetization** | Ships `MIT` framework code at `$0` atop `GPL-3.0-or-later` GNU Emacs with zero commercial SaaS tier (`Undisclosed` donation support). |
| **Sales Motion & Adoption Loop** | Hooks developers via `bin/doom install`, declarative `init.el` flags (`+lsp`, `+roam2`), `bin/doom sync --env`, and `bin/doom doctor` diagnostics. |
| **Ecosystem, Partnerships & Moats** | Builds high switching friction via `Evil` keymaps, `Magit` hunk staging, `Org-roam` backlinks, `Vertico`/`Consult` narrowing, and `:pin "<sha>"` Lisp curation. |
| **Retention, Expansion & Risks** | Risks attrition from single-threaded Elisp GC freezes on huge diffs, native-comp upgrade churn, unsandboxed Lisp extensions, and `GPL-3.0` compliance barriers. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Doom Emacs practitioners hit by single-threaded Elisp GC freezes on large Git diffs, native-compilation upkeep, and enterprise bans on `GPL-3.0-or-later` or unsandboxed extensions.
* **Migration and proof-of-value motion:** Mirror `SPC` mnemonic prefixes and `Evil` modal keys in `srx-ui`/`srx-tui` (`ADR-0001`), `Magit`-grade staging in `srx-vcs`, and async `ropey` edits (`ADR-0004`). Store `Org`-style Markdown runbooks in `refs/sharbh/docs/*` with `loro`, plus `srx sync`/`srx doctor`.
* **Counter-messaging:** Deliver Doom's workflow cohesion inside a clean-room `MIT` pure-Rust multi-surface ADE with `WASI 0.3` + `Cedar` sandboxes, `srx-audit.db` runbook receipts, and `srx-oracle` holdouts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Unmatched workflow cohesion across mnemonic `SPC` menus, `Magit` hunk/line staging, `Org-mode` plain-text runbooks/backlinks, and `doom doctor` diagnostics.
* Clean declarative module management (`doom sync` / `doom sync --env`).

### How Sharbh Outperforms or Uses It
* **Pure-Rust `MIT` clean-room rebuild:** Copies zero `GPL-3.0` Emacs or Elisp code; captures observable UX inside `srx-ui`, `srx-tui`, and `srx-vcs` ([ADR-0001](../../adr/0001-ui.md), [ADR-0004](../../adr/0004-buffer.md)).
* **`Magit`-class Git view (`srx-vcs`):** Ships keyboard-first hunk/line staging, interactive rebase, and `ChangeId` history across CLI, GUI, web, and tablet.
* **`Org`-style Git docs and runbooks:** Stores plain-text Markdown, `loro` CRDT co-editing, backlinks, relational tables, and typed executable blocks in `refs/sharbh/docs/*`.
* **Declarative `srx sync` and `srx doctor`:** Audits `.srx/` flags, local binaries, sandbox health, and SBOM compliance purely in Rust.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `GPL-3.0-or-later` Emacs runtime dependencies inside core crates.
* No single-threaded Lisp GC pauses blocking large diffs or edits.
* No unsandboxed editor extensions carrying ambient host privileges.

---

## Primary Sources

* [doomemacs/core GitHub repository](https://github.com/doomemacs/core)
* [doomemacs/core releases (`v2.2.4`)](https://github.com/doomemacs/core/releases)
* [Doom Emacs official documentation](https://docs.doomemacs.org/)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Collaboration Feature Spec](../../features/collaboration.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Feature Matrix](../../features/matrix.md)
* [Design Directory Index](../README.md)
