# Sublime Text

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source / Distribution:** [Sublime Text](https://www.sublimetext.com) | [sublimelsp/LSP](https://github.com/sublimelsp/LSP)
* **Access & License:** **Proprietary** (paid license per three-year upgrade cycle; companion Git client Sublime Merge sold separately)
* **Language / Stack:** **C++** core, OpenGL/Metal GPU renderer, `.sublime-syntax` DFA grammar engine, embedded Python 3.8 plugin API (`sublimelsp/LSP` and community ACP plugins)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Sublime Text**
<!-- srx:research:start -->
* **Verified Snapshot:** source `sublimetext.com` (`ST4` C++ + GPU + `.sublime-syntax` + `sublimelsp/LSP`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `subl` launcher opens files, folders, diffs, and wait-mode editor prompts from terminals. |
| **TUI** | None | No headless terminal UI ships; SSH editing relies on external sync/forwarders. |
| **Desktop GUI** | Full | Native GPU-accelerated C++ desktop editor across macOS, Windows, and Linux. |
| **IDE** | Partial | Achieves IDE-class diagnostics/completion via `sublimelsp/LSP` and community ACP packages. |
| **Web** | None | Desktop-only binary. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sub-100 ms cold start:** Launches in `<100 ms` with roughly `30-80 MB` idle RAM — the classic latency baseline beating Electron editors by an order of magnitude.
* **`.sublime-syntax` DFA grammars:** Compiles syntax definitions into non-backtracking deterministic finite automata, preventing regex catastrophic backtracking on minified or generated files.
* **Community ACP integration:** Third-party Package Control ACP packages attach external agents (Claude Code, Junie CLI, OpenRouter tools) into native Sublime buffers with `@` file completion.
* **Instant session snapshots:** Hot-exits and restores unsaved buffers and workspace tabs immediately across restarts.

---

## Core Concepts and Technical Mechanisms

* **Multi-cursor / multi-selection editing:** Applies simultaneous column, regex, and incremental-match edits across disjoint buffer spans cleanly.
* **`Goto Anything` + Command Palette:** Combines fuzzy file open, symbol jump (`@`), line jump (`:`), and commands inside one keyboard-first modal overlay.
* **Large-file fluency:** Streams and scrolls multi-hundred-megabyte logs and source files without stalling the UI thread.
* **Companion tool split:** Separates Git staging, blame, and merge resolution into paid companion app Sublime Merge.

```mermaid
flowchart LR
    Key["Keyboard / Multi-Cursor Input"] --> Core["Sublime C++ Core (Proprietary)"]
    Core --> Dfa[".sublime-syntax DFA Highlighting"]
    Core --> Gpu["OpenGL / Metal GPU Renderer"]
    Core --> Py["Embedded Python 3.8 Plugin Host (Unsandboxed)"]
    Py --> Lsp["sublimelsp/LSP + Community ACP Plugins"]
```

---

## Empirical Metrics and Benchmarks

* **Cold-start & idle RAM baseline:** `<100 ms` startup and `~30-80 MB` idle RAM on standard desktop workstations (exact ST4 builds vary by loaded plugins; `Unmeasured` inside Sharbh CI).
* **Large-file memory scaling:** Handles multi-hundred-megabyte files smoothly relative to Electron DOM editors (`Unmeasured` side-by-side vs. `srx-editor` `ropey`).
* **Upgrade license cycle:** Paid three-year license cycle covers Sublime Text; Sublime Merge requires a separate purchase.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed Python 3.8 plugins:** Third-party Package Control extensions execute under the host user's full privileges and Python GIL with zero `WASI 0.3` memory isolation or capability gating.
* **Closed proprietary core:** Prevents source auditing, custom security patches, or redistribution inside `MIT` Sharbh.
* **No native agentic security plane:** Lacks `Cedar` policies, OS sandboxing (`Landlock`/`seccomp`/Seatbelt), `TrustRank` tagging, or `srx-oracle` blind holdouts.
* **Split Git ergonomics:** Requires buying/running a separate GUI app (`Sublime Merge`) for full Git staging and conflict resolution.

---

## Architectural Trade-offs and Limitations

* **Desktop-only footprint:** No SSH TUI, browser web client, mobile, tablet, or TV continuity.
* **Legacy Python extension model:** Python 3.8 GIL limits concurrency and narrows capability isolation compared to `WASI 0.3`.
* **No persistent daemon or PTY mux:** Cannot detach long-running agent processes cleanly across UI crashes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Sets the native GPU speed bar (`<100 ms` startup, `30-80 MB` RAM, effortless multi-cursor editing).
* Crisp fuzzy navigation (`Goto Anything`) and reliable non-backtracking `.sublime-syntax` highlighting.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-editor` + `gpui`:** Matches native GPU speed across macOS, Windows, and Linux atop `MIT` `ropey` (`ADR-0001`, `ADR-0004`, `FF-EDT-001`) with zero proprietary code.
* **Unified `Goto Anything` + multi-cursor:** Ships multi-selection transactions and fuzzy file/symbol/line overlays across GUI, TUI, and tablet clients (`ADR-0002`).
* **Optional `syntect` fallback + `WASI 0.3` extensions:** Uses `tree-sitter` first with permissive `MIT` `syntect` fallback for `.sublime-syntax` grammars, replacing unsandboxed Python plugins with capability-bounded `WASI 0.3` (`ADR-0005`, `ADR-0006`).
* **Built-in Git + agentic kernel:** Unifies editor, persistent `srx-pty` mux, Magit-class staging, `Cedar` policy, and P2P collaboration inside one `MIT` ADE (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on closed-source proprietary licensing or split paid upgrade cycles for core Git staging.
* Never ship unsandboxed Python 3.8 GIL plugins lacking `WASI 0.3` capability boundaries.
* Never restrict fast native editing to desktop GUI only without TUI/remote attach.

---

## Primary Sources

* [Sublime Text Official Site](https://www.sublimetext.com)
* [sublimelsp/LSP Package Repository](https://github.com/sublimelsp/LSP)
* [Package Control: ACP Client Packages](https://packagecontrol.io)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0001: GPU UI Framework](../../adr/0001-ui.md)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)
* [Design Directory Index](../README.md)
