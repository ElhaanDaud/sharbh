# Doom Emacs (`doomemacs/core`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source / Distribution:** [doomemacs/core](https://github.com/doomemacs/core) (renamed from `doomemacs/doomemacs`)
* **Access & License:** **MIT** configuration framework atop **GNU Emacs (`GPL-3.0-or-later`)** — clean-room UX reference only; zero `GPL-3.0` Emacs or Elisp code copied
* **Language / Stack:** Emacs Lisp modules, `Evil` modal layer, `Magit`, `Org-mode` / `Org-roam`, `Vertico` / `Consult` narrowing, and declarative `doom` CLI (`doom sync`, `doom doctor`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Doom Emacs (`doomemacs/core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `doomemacs/core` | SPDX `MIT` | release `v2.2.4` | stars `22,871` | pushed `2026-12-12` | verified `2026-12-20` (`github-api`)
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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Unmatched workflow cohesion across mnemonic `SPC` menus, `Magit` hunk/line staging, `Org-mode` plain-text runbooks/backlinks, and `doom doctor` diagnostics.
* Clean declarative module management (`doom sync` / `doom sync --env`).

### How Sharbh Outperforms or Uses It
* **Pure-Rust `MIT` clean-room rebuild:** Copies zero `GPL-3.0` Emacs or Elisp code; captures observable UX inside `srx-ui`, `srx-tui`, and `srx-vcs`.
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
* [Doom Emacs official documentation](https://docs.doomemacs.org/)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Collaboration Feature Spec](../../features/collaboration.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Feature Matrix](../../features/matrix.md)
* [Design Directory Index](../README.md)
