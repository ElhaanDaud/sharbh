# Neovim (`neovim/neovim`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source Repository:** `https://github.com/neovim/neovim`
* **Access and License:** Open-source **`Apache-2.0`** (with legacy Vim charityware portions)
* **Language / Stack:** C core, `libuv`, `LuaJIT`, MessagePack-RPC, `Tree-sitter`, and built-in `LSP` client
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neovim/neovim` | SPDX `NOASSERTION` | release `v0.13.0` | stars `104,488` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Neovim modernized modal Vim editing with asynchronous IO, embedded Lua scripting, and a headless RPC architecture.

* **Composable modal grammar:** Combines operators, motions, text objects, marks, registers, and keyboard macros for high-speed editing.
* **Headless MessagePack-RPC:** Separates the editor engine from UI clients so terminals, GUIs, and browsers attach over one protocol.
* **Built-in `Tree-sitter` and `LSP`:** Ships incremental syntax parsing, structural queries, diagnostics, and language-server wiring in core.
* **Fast terminal launch:** Starts in under `20 ms` in SSH and headless sessions with low RAM use.

---

## Architectural Trade-offs and Limitations

* **C memory-safety debt:** Retains a large legacy C codebase vulnerable to pointer and buffer bugs compared with pure Rust.
* **Single-threaded LuaJIT loop:** Blocking plugin calls stall UI frames and input responsiveness.
* **Unsandboxed plugins:** Arbitrary Lua and Vimscript plugins inherit full user filesystem, process, and network access with zero `Cedar` or `WASI 0.3` guards.
* **No built-in ADE plane:** Lacks native Task DAG orchestration, local LLM routing, `srx-oracle` blind holdouts, persistent PTY mux, or built-in P2P A/V collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Sets the standard for composable modal text editing, keyboard macros, and headless client-server RPC separation.
* Delivers sub-`20 ms` SSH launch speed with first-class `Tree-sitter` and `LSP` integration.

### How Sharbh Outperforms or Uses It

* **Memory-safe Rust core:** Reimplements modal operators, motions, marks, registers, and macros natively atop `ropey` (`MIT`, per [ADR-0004](../../adr/0004-buffer.md)) with zero C Vim core.
* **Five-surface framed RPC:** Extends the headless-engine principle across CLI/TUI, desktop GUI, `wasm32` web, mobile, and tablet clients via `srx-proto`.
* **`WASI 0.3` plugin isolation:** Replaces unsandboxed LuaJIT plugins with capability-scoped `WASI 0.3` extensions and confined `psychoscript` PTC (per [ADR-0007](../../adr/0007-sandbox.md)).

### Structural Weaknesses Sharbh Refuses to Inherit

* Legacy C editor core and Vimscript compatibility weight.
* Unsandboxed Lua plugins sharing the main UI thread and host credentials.
* Absence of policy gates, blind holdouts, and persistent terminal multiplexing.

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [Neovim AI Dossier](../neovim-ai/README.md)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)
* [ADR-0007: PTC and Extension Boundary](../../adr/0007-sandbox.md)
* [Design Directory Index](../INDEX.md)
