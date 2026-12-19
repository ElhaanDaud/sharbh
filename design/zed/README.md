# Zed

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Split: **`gpui` Apache-2.0** (`0.2.x–0.3.x`, standalone `zed-industries/gpui` Dec 2026); editor/rope/`sum_tree` **GPL-3.0-or-later**; server/collab (`crates/collab`) **AGPL-3.0-or-later** *(exact latest `Cargo.toml` header unverified)*
* **Language / Stack:** Rust, GPUI (Metal/Vulkan/WASM), custom `Rope`/`SumTree` buffers, CRDT multiplayer, built-in voice/text/screen-share
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Zed (`gpui`)** (`zed-industries/zed`)

---

## Core Concepts & Technical Mechanisms

Zed is a native Rust code editor designed around a single-process, multithreaded in-memory core rather than the out-of-process RPC split pioneered by `xi-editor`. Keeping the text buffer, selection state, layout tree, and GPU renderer inside the same address space preserves atomic commits within a 16 ms frame budget (120 fps target on supported displays) and eliminates offset drift between cursors, scrollbars, and syntax highlighters.

Key technical mechanisms verified against public releases through December 2026:

* **Standalone `gpui` (`Apache-2.0`):** Zed Industries spun `gpui` out to `zed-industries/gpui` (`crates.io` v0.3.0) in December 2026, adding WebAssembly compilation alongside native Metal and Vulkan rendering backends.
* **Custom `Rope`/`SumTree` and CRDT Buffers:** Zed tracks buffer text, display maps, and collaborative edits using rope-backed B-trees (`SumTree`) paired with CRDT identifiers for multiplayer channels and shared worktrees. These crates reside under copyleft licensing inside `zed-industries/zed`.
* **`Zeta` Edit Prediction:** Built-in open-weight edit prediction delivers low-latency next-edit suggestions directly inside the editor viewport without waiting on multi-second chat turns.
* **Native ACP Host:** Zed acts as a host for Agent Client Protocol (ACP) coding agents, decoupling external agent execution from the in-process editor buffer.

### `xi-editor` Failure Modes Zed Avoids

Raph Levien's 2020 `xi-editor` retrospective documented why routing keystrokes and plugin text caches across asynchronous JSON-RPC pipes broke down:

* **Coordinate ambiguity:** Async latency between front-end input and `xi-core` mutations caused selection drift and split grapheme clusters whenever user edits raced background updates.
* **Broken atomic frame guarantees:** Eventual-consistency RPC streams allowed coupled views (scrollbars, minimaps, editor lines) to desync inside a 16 ms frame.
* **Out-of-process plugin cache tax:** Maintaining synchronized text caches inside external highlighter/plugin processes required fragile OT-like reconciliation protocols whose complexity outweighed raw Rust/rope speedups.

### Surfaces and Unofficial / Power-User Variations

* **Agent Protocol:** Zed supports `ACP v2` for external CLI agents and structured tool turns.
* **Agent Panel:** The Agent Panel runs parallel native agents and external CLI agents in one pane.
* **Debugger:** An integrated `DAP` debugger executes step control and breakpoint inspection inside the editor.
* **Prediction Model:** `Zeta2` provides open-weight prediction for multi-line next edits inside the editor viewport.

---

## Architectural Trade-offs & Limitations

* **Copyleft split inside `zed-industries/zed`:** While `gpui` is `Apache-2.0`, editor/core crates (`crates/rope`, `sum_tree`) carry `GPL-3.0-or-later`, and server-side collaboration (`crates/collab`) has been described in Zed's open-source announcement as `AGPL-3.0-or-later` (exact `license` field on the latest commit could not be directly inspected). Neither set of copyleft crates can enter Sharbh's `MIT OR Apache-2.0` core.
* **Standalone `gpui` maturity:** At v0.3.0 standalone, `gpui` demands strict Rust borrow-checker patterns for retained entity handles, and leaves higher-level component kits and theme libraries to external repositories.
* **Extension ecosystem gap:** Native extension support is narrower than VS Code's Open VSX catalog.
* **Unverified hosted/binary terms:** Official Zed binaries and hosted AI/cloud services are governed by Zed Industries Terms of Service rather than OSS licenses.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves a single-process Rust editor core with GPU-accelerated rendering hits 120 fps frame targets without Electron/Chromium memory overhead.
* Provides a standalone `Apache-2.0` GPU UI framework (`gpui`) with native Metal, Vulkan, and WASM backends.
* Validates ACP as a clean editor-to-agent process boundary while keeping typing and layout synchronous in-process.

### How Sharbh Outperforms or Uses It
* **ADR-gated `Foundation` UI candidate:** Sharbh evaluates standalone `Apache-2.0` `gpui` inside `srx-ui` behind an Architecture Decision Record alongside `MIT` `rune`, `iced`, and `floem`, while shipping a Ratatui TUI baseline for headless/SSH workflows.
* **Clean-room pure-Rust core (zero GPL/AGPL crates):** Sharbh builds `srx-editor` strictly from permissive crates (`MIT` `ropey`, `tree-sitter`) with in-process synchronous edits, disk-canonical worktree files, and `(client_id, lamport_ts)` batch sync guarded by `BufferRev` CAS and explicit file leases—keeping `srxd` below `<50 MB` idle RSS.
* **Unified 16-track ADE boundary:** Rather than embedding collaboration servers or agent runtimes inside the editor binary, Sharbh isolates multiplayer (`srx-collab` on `iroh` + MLS), language servers (`srx-index`), PTYs (`srx-pty`), and untrusted execution (`srx-sandbox`) behind explicit framed UDS RPC and monotonic revision IDs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Strong copyleft (`GPL-3.0-or-later` / `AGPL-3.0-or-later`) contamination inside core editor buffers, rope/tree structures, or collaboration servers.
* Tight coupling of official binaries to vendor-hosted cloud/AI Terms of Service or telemetry pipelines.
* Out-of-process `xi-editor`-style async RPC on the local keystroke path; async IPC stays strictly at external peer boundaries (LSP, MCP, ACP, WASI).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
