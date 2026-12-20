# Helix

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [helix-editor/helix](https://github.com/helix-editor/helix)
* **Access & License:** Open-source, **MPL-2.0** (weak file-level copyleft)
* **Language / Stack:** **Rust** TUI (`helix-core`, `helix-view`, `helix-term`, `helix-lsp`), Tree-sitter, optional Steel Scheme plugin branch (`steel-event-system`, PR `#8675`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Helix** (`helix-editor/helix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helix-editor/helix` | SPDX `MPL-2.0` | release `25.07.1` | stars `47,333` | pushed `2026-11-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launches terminal sessions directly against files, paths, and health checks (`hx --health`). |
| **TUI** | Full | Primary surface: modal selection-first editor with built-in pickers, LSP popups, and Tree-sitter highlights. |
| **Desktop GUI** | None | No official native GPU desktop frontend ships inside `helix-editor/helix`. |
| **IDE** | Partial | Delivers IDE-grade LSP, DAP (experimental), and Tree-sitter ergonomics inside a terminal. |
| **Web** | None | No browser runtime ships. |
| **Mobile** | None | Terminal emulator access only (for example Termux). |
| **Tablet** | None | Terminal emulator access only. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`hx --health` diagnostics:** Reports active LSP servers, formatters, DAP adapters, and compiled Tree-sitter grammar availability per language.
* **Experimental Steel Scheme branch (`steel-event-system`):** Long-running PR `#8675` embeds the `MIT OR Apache-2.0` Steel Scheme interpreter; users build forks from source or use rolling packages (`helix-steel-git`, `steelix`).
* **Custom `languages.toml` overrides:** Configures multiple concurrent LSP servers, auto-format commands, and grammar pins without writing Lua or Vimscript.
* **Stable release gap:** Official release `25.07.1` omits a built-in runtime plugin system; `.scm` plugins (`oil.hx`, `vim.hx`) remain branch-dependent.

---

## Core Concepts and Technical Mechanisms

* **Clean workspace crate split:** Separates buffer and transaction math (`helix-core`), viewport/document state (`helix-view`), LSP plumbing (`helix-lsp`), and terminal rendering (`helix-term`).
* **Rope buffer + multi-selection transactions:** Applies every edit as an atomic `Transaction` mapping `ChangeSet` operations across arbitrary simultaneous cursors while keeping undo history consistent.
* **Selection-first modal grammar:** Follows Kakoune ordering (select noun first, then apply verb) so visual feedback precedes destructive edits.
* **Batteries-included Tree-sitter and LSP:** Ships syntax highlighting, structural text objects, indentation, diagnostics, hover, and completion out of the box.
* **Steel Scheme embedding (experimental):** Bridges synchronous bytecode-evaluated Scheme plugins onto editor events via an external branch (`PR #8675`).

```mermaid
flowchart LR
    Key["Terminal Input (crossterm)"] --> Term["helix-term (Event Loop)"]
    Term --> View["helix-view (Selections / Viewports)"]
    View --> Core["helix-core (Ropey + ChangeSet)"]
    View --> Ts["Tree-sitter AST Queries"]
    View --> Lsp["helix-lsp (Async Client)"]
    Term -. "PR #8675 fork only" .-> Steel["Steel Scheme Engine"]
```

---

## Release Notes and Feature Evolution

* **`25.07.1` (`pushed 2026-11-30`, `47,333` stars, `MPL-2.0`):** Replaced the Tree-sitter layer with **Tree-house**, added the hierarchical File Explorer picker (`<space> e`), added LSP `textDocument/documentColor` inline swatches, and introduced `:!` / `:|` command shorthands.
* **Plugin branch status:** Steel Scheme runtime extensibility remains unmerged on PR `#8675` (`helix-steel-git`, `steelix`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **User config** | `~/.config/helix/config.toml` (`%APPDATA%\helix\config.toml`) | Editor UI, theme, and modal `[keys.normal]` / `[keys.normal.space]` tables | `.srx/config.toml` key maps |
| **Language & LSP config** | `languages.toml`, `.helix/languages.toml` | `[language-server.*]` and `[[language]]` multi-LSP overrides | `srx-index` LSP registry |
| **Health check** | `hx --health` | Lists active LSPs, formatters, DAP adapters, and grammars | `srx doctor` |
| **Pickers** | `<space> f`, `<space> e` | Recursive fuzzy file picker vs. hierarchical File Explorer | `Mod+P` / tree drawer |
| **Command shorthands** | `:!`, `:|` | Runs shell command or pipes active selection | `srx-editor` pipe action |

---

## Developer Workflow Analysis

1. **Environment check:** Developer runs `hx --health` and pins per-project language servers inside `.helix/languages.toml`.
2. **File navigation:** Developer jumps directly with `<space> f` or browses directory structure using `<space> e`.
3. **Selection-first editing:** Developer selects AST nouns or multi-cursor ranges first, then applies atomic `Transaction` / `ChangeSet` verbs.
4. **Shell piping and LSP check:** Developer transforms selections via `:|` and reads inline LSP diagnostics and `documentColor` swatches in place.

---

## Empirical Metrics and Benchmarks

* **Adoption and release activity:** `47,333` GitHub stars (`helix-editor/helix`, release `25.07.1`, pushed `2026-11-30`).
* **Keystroke latency vs. `srx-editor`:** Comparative p99 input-to-frame measurements on 50 MB source files remain `Unmeasured` inside Sharbh harnesses; Sharbh targets `<16 ms` end-to-end keystroke latency.
* **Idle memory footprint:** Baseline RSS with multiple Tree-sitter grammars and LSP servers remains `Unmeasured` in standardized comparisons.

---

## Security Posture, CVEs, and User Pain Points

* **No major CVEs verified in core editor:** No critical published CVEs are recorded in this dossier; LSP servers spawned from untrusted repos carry subprocess trust risks.
* **`MPL-2.0` file-level copyleft:** Modifying copied Helix files forces `MPL-2.0` license propagation, which conflicts with Sharbh's strict `MIT` core and permissive dependency allowlist.
* **Unmerged plugin ecosystem:** Years of waiting on PR `#8675` leaves stable users without official runtime extensibility or stable plugin API guarantees.
* **Async threading friction in Steel:** Bridging a synchronous Scheme interpreter against async Rust background tasks limits heavy concurrent plugins.
* **Sparse plugin documentation:** Writing non-trivial `.scm` plugins requires inspecting upstream PR diffs rather than finalized API references.

---

## Architectural Trade-offs and Limitations

* **TUI-only scope:** Lacks a GPU canvas for side-by-side DAG graphs, live browser previews, voice controls, and rich multimedia diff reviews.
* **Single-language extension bet:** Scheme narrows contributor adoption compared to multi-language `WASI 0.3` components, `MCP` tools, and `SKILL.md` packs.
* **No agent control plane:** Ships without isolated CoW worktrees, OS sandboxing, `Cedar` authorization, `VerificationEnvelope` holdouts, or daemon/PTY handover.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reliable atomic multi-selection `Transaction` and `ChangeSet` editing atop a rope buffer.
* Zero-config Tree-sitter text objects and built-in LSP ergonomics inside a compact Rust binary.
* Clean separation between pure text/transaction logic and terminal UI rendering.

### How Sharbh Outperforms or Uses It

* **Pure `MIT` `ropey` core with zero `MPL-2.0` code:** Clean-room implements atomic multi-selection transactions inside `srx-editor` atop `MIT` `ropey` and `tree-sitter`, keeping every Sharbh core crate under `MIT` (`ADR-0001`, `ADR-0002`, `FF-EDT-001`).
* **One editor core across TUI and GPU desktop:** Both the Ratatui SSH/CLI client and the GPU desktop shell (`srx-ui`) embed `srx-editor` in-process, delivering unified undo, AST text objects, and split diffs without async RPC lag (`ADR-0003`).
* **Capability-bounded multi-language extensions:** Exposes `WASI 0.3` (`srx-wasm` with fuel and memory caps), `MCP`, `ACP`, `SKILL.md`, and sandboxed `psychoscript` PTC instead of an in-process Scheme fork (`ADR-0004`, `ADR-0005`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never copy or link `MPL-2.0` editor source files inside Sharbh's `MIT` core workspace.
* Never restrict core editing to TUI-only layouts without DAG, preview, and visual review canvases.
* Never rely on an unmerged single-language interpreter branch lacking capability attenuation.

---

## Primary Sources

* [helix-editor/helix Repository](https://github.com/helix-editor/helix)
* [Helix 25.07.1 Release Notes](https://github.com/helix-editor/helix/releases/tag/25.07.1)
* [Helix Steel Plugin Tracking PR #8675](https://github.com/helix-editor/helix/pull/8675)
* [mattwparas/steel Scheme Engine](https://github.com/mattwparas/steel)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
