# Helix

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [helix-editor/helix](https://github.com/helix-editor/helix)
* **Access & License:** Open-source, **MPL-2.0** (weak file-level copyleft)
* **Language / Stack:** Rust TUI (`helix-core`, `helix-view`, `helix-term`, `helix-lsp`), Tree-sitter, Steel Scheme plugin branch (`steel-event-system`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Helix** (`helix-editor/helix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helix-editor/helix` | SPDX `MPL-2.0` | release `25.07.1` | stars `47,333` | pushed `2026-11-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Helix is a terminal-first modal editor written in Rust that pairs Kakoune-style selection-first editing with built-in Tree-sitter and LSP integration.

* **Workspace Split:** Cleanly divides buffer/transaction logic (`helix-core`), view/viewport state (`helix-view`), LSP client plumbing (`helix-lsp`), and terminal rendering (`helix-term`).
* **Rope Buffer + Multi-Selection Transactions:** Every edit applies as an atomic `Transaction` mapping a set of `ChangeSet` operations across arbitrary simultaneous cursors/selections, keeping undo history and selection invariants consistent.
* **Batteries-Included Tree-sitter and LSP:** Syntax highlighting, structural text objects, indentation, diagnostics, hover, and completion ship pre-wired rather than requiring third-party plugin stacks.
* **Steel Scheme Plugin System:** Active development branches (`steel-event-system` / `cargo xtask steel`) embed Steel, a Rust-written Scheme dialect, with `.scm` plugins and the `forge` package manager *(verified usable via source builds; not confirmed merged to default `master` as of December 2026)*.

---

## Architectural Trade-offs & Limitations

* **MPL-2.0 file-level copyleft:** Modifications to Helix source files must remain `MPL-2.0`, creating mixed-license maintenance overhead inside a strictly `MIT OR Apache-2.0` workspace.
* **TUI-only surface:** No native GPU desktop canvas, embedded diff/DAG visualization, audio/video collaboration, or live browser preview surface.
* **Plugin language friction:** Scheme (`Steel`) narrows contributor reach compared to `WASI 0.3` (multi-language), `MCP`, or `SKILL.md`.
* **Standalone editor scope:** Lacks isolated agent worktrees, OS sandboxing, `Cedar` policy gating, `VerificationEnvelope` holdouts, and persistent daemon/PTY handover.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reliable selection-first multi-cursor transaction model backed by a rope buffer.
* Zero-config Tree-sitter text objects and built-in LSP ergonomics inside a low-memory terminal binary.
* Clean workspace separation between pure text/transaction logic and terminal UI rendering.

### How Sharbh Outperforms or Uses It
* **Pure `MIT` `ropey` core with zero MPL-2.0 code:** Sharbh implements atomic multi-selection `Transaction` and `ChangeSet` primitives natively inside `srx-editor` atop `MIT` `ropey` and `tree-sitter`, keeping every crate `MIT OR Apache-2.0` and avoiding `MPL-2.0` file-level tracking.
* **Shared core across TUI and GPU desktop:** Both the Ratatui TUI client (for SSH/CLI baseline) and the GPU desktop client (`srx-ui`) embed `srx-editor` in-process, avoiding the `xi-editor` async RPC trap while delivering unified keystroke undo, structural AST selection, and split diffs.
* **Multi-language safe extension planes:** Instead of embedding a Scheme interpreter inside the editor process, Sharbh exposes `WASI 0.3` (`srx-wasm` on `wasmtime 48.0` LTS with `fuel`/memory caps), `MCP`, `ACP`, `SKILL.md`, and sandboxed `psychoscript` PTC.

### Structural Weaknesses Sharbh Refuses to Inherit
* `MPL-2.0` file-level copyleft obligations inside core editing crates.
* TUI-only constraints that prevent rich DAG review, Refinery queues, live previews, and visual diff overlays.
* Niche single-language plugin runtimes lacking strict capability attenuation and memory/fuel limits.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
