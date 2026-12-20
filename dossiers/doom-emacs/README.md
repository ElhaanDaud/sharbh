# Doom Emacs (`doomemacs/core`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source Repository:** [doomemacs/core](https://github.com/doomemacs/core) *(renamed from `doomemacs/doomemacs`)*
* **Access and License:** **`MIT`** configuration framework atop **GNU Emacs (`GPL-3.0-or-later`)** — clean-room UX reference only; zero `GPL-3.0` Emacs or Elisp code copied
* **Language / Stack:** Emacs Lisp modules, `Evil` modal layer, `Magit`, `Org-mode`, `Vertico`/`Consult` narrowing, and declarative `doom` CLI
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `doomemacs/core` | SPDX `MIT` | release `v2.2.4` | stars `22,871` | pushed `2026-12-12` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Doom Emacs showcases one of the deepest keyboard-driven developer workflows in software engineering.

* **Mnemonic `SPC` leader taxonomy:** Organizes files, buffers, Git, projects, search, windows, and tasks under consistent single-letter prefixes.
* **`Evil` modal ergonomics:** Pairs Vim-style modal editing with project-scoped workspaces and fast window navigation.
* **Magit-class Git UI:** Delivers keyboard-first diff inspection, individual hunk and line staging, interactive rebase, and reflog undo.
* **`Org-mode` and `Org-roam`:** Combines plain-text outliners, executable code blocks, agenda tasks, backlinks, and knowledge graphs inside Git.
* **Vertico/Consult narrowing:** Filters buffers, symbols, ripgrep hits, and commands incrementally inside a unified minibuffer.
* **Declarative `doom sync` and `doom doctor`:** Validates module flags, byte-compilation state, and missing external tools deterministically.

---

## Architectural Trade-offs and Limitations

* **`GPL-3.0-or-later` host runtime:** GNU Emacs copyleft bars linking or bundling Emacs/Elisp inside Sharbh's `MIT` pure-Rust core.
* **Single-threaded Elisp GC pauses:** Heavy buffers, LSP traffic, and large Git diffs freeze the Emacs display loop.
* **Complex startup and Elisp stack:** Requires maintaining Emacs builds, native-comp toolchains, and large Lisp dependency trees.
* **No sandboxed agentic plane:** Lacks `WASI 0.3` isolation, `Cedar` policy gates, blind holdouts, or P2P BitTorrent artifact swarming.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrates unmatched cohesion across mnemonic `SPC` menus, Magit hunk/line staging, Org plain-text runbooks/backlinks, and `doom doctor` diagnostics.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `MIT` clean-room rebuild:** Copies zero `GPL-3.0` Emacs or Elisp code. Captures observable UX inside `srx-ui`, `srx-tui`, and `srx-vcs`.
* **Magit-class Git view in `srx-vcs`:** Provides keyboard-first hunk/line staging, interactive rebase, and `ChangeId` history across CLI, GUI, web, and tablet.
* **Org-style Git docs and executable runbooks:** Powers `refs/sharbh/docs/*` with plain-text Markdown, `loro` CRDT co-editing, backlinks, relational tables, and typed executable blocks (zero Notion subscription).
* **Declarative `srx sync` and `srx doctor`:** Checks `.srx/` module flags, local tools, sandbox health, and SBOM compliance cleanly in Rust.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0-or-later` Emacs runtime dependencies inside core crates.
* Single-threaded Lisp garbage-collection pauses during large diffs or edits.
* Unsandboxed Lisp evaluation with full host privileges.

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Collaboration Feature Spec](../../features/collaboration.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Feature Matrix](../../features/matrix.md)
* [Design Directory Index](../README.md)
