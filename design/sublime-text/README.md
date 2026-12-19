# Sublime Text

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source Website:** `https://www.sublimetext.com` (`Sublime HQ`)
* **Access and License:** **Proprietary** (paid license per three-year upgrade cycle; companion Git client: Sublime Merge)
* **Language / Stack:** C++ core, OpenGL/Metal GPU renderer, `.sublime-syntax` DFA grammar engine, embedded Python 3.8 plugin API
* **Sharbh Verdict:** **`Supersede`**

---

## Core Concepts and Technical Mechanisms

Sublime Text sets the latency benchmark for lightweight desktop code editing across macOS, Windows, and Linux.

* **Fast startup and low memory:** Opens in under `100 ms` with roughly `30–80 MB` idle RAM, outperforming Electron editors by an order of magnitude.
* **Large-file fluency:** Loads and scrolls multi-hundred-megabyte logs and source files without freezing the UI thread.
* **Multi-cursor and multi-selection:** Provides fast simultaneous column, regex, and incremental-match edits across disjoint spans.
* **`Goto Anything` and Command Palette:** Combines fuzzy file open, symbol jump (`@`), line jump (`:`), and keyboard-driven commands in one modal overlay.
* **`.sublime-syntax` DFA grammars:** Uses non-backtracking regex state machines that avoid catastrophic backtracking during highlighting.
* **Instant session persistence:** Switches projects immediately while unsaved buffers restore safely across restarts.

---

## Architectural Trade-offs and Limitations

* **Closed proprietary license:** Prevents auditing, forking, or redistributing the editor core inside Sharbh.
* **Unsandboxed Python 3.8 plugins:** Runs third-party extensions under the Python GIL without `WASI 0.3` memory isolation or capability controls.
* **No native agentic plane:** Lacks built-in multi-agent Task DAGs, `Cedar` policy gates, blind-holdout `ade-oracle`, persistent PTY mux, Git 3.0 Refinery, or P2P collaboration.
* **Split companion tools:** Separates Git staging and merge workflows into paid companion Sublime Merge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves native GPU code editing delivers under `100 ms` startup, minimal RAM, and effortless multi-cursor ergonomics.
* Demonstrates crisp fuzzy navigation (`Goto Anything`) and reliable `.sublime-syntax` highlighting.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `ade-editor-core` + `gpui`:** Matches native GPU speed on macOS, Windows, and Linux atop `ropey` (`MIT`, per [ADR-0004](../../adr/buffer.md)) with zero proprietary code.
* **First-class multi-cursor and `Goto Anything`:** Implements multi-selection transactions and fuzzy file/symbol/line overlays natively across GUI, TUI, and tablet clients.
* **Optional `syntect` fallback:** Uses `Tree-sitter` first and can evaluate permissive `MIT` Rust `syntect` for `.sublime-syntax` fallback grammars.
* **Built-in agentic and Git plane:** Unifies editor, persistent PTY mux, Magit-class Git staging, `Cedar` policy, and P2P collaboration in one `MIT` ADE.

### Structural Weaknesses Sharbh Refuses to Inherit

* Closed-source proprietary licensing and paid upgrade cycles.
* Unsandboxed Python 3.8 GIL plugins lacking `WASI 0.3` capability boundaries.
* Separate paid companion app for core Git workflows.

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0001: GPU UI Framework](../../adr/ui.md)
* [ADR-0004: Text Buffer Line](../../adr/buffer.md)
* [Design Directory Index](../INDEX.md)
