# Zellij

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust, Tokio, Wasmtime (WASI), Protobuf IPC
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Zellij** (`zellij-org/zellij`)

---

## Core Concepts & Technical Mechanisms

* **Decoupled Client-Server Persistence:** Separates the terminal session server from attached clients using Protocol Buffers IPC so shells, layouts, and scrollback survive disconnects and support simultaneous multiplayer attachment across local and web clients.
* **Sandboxed WASI Plugin Runtime (`zellij-tile`):** Embeds **Wasmtime** to execute language-agnostic WebAssembly (WASI) plugins driving status bars, fuzzy pickers, session managers, and layout widgets with explicit permission grants.
* **Declarative Layouts & Floating Panes:** Defines repeatable multi-pane/tab workspace topologies declaratively, pairing tiled panes with floating command overlays and discoverable keybinding HUD bars.
* **Kitty Keyboard Protocol Support:** Uses progressive enhancement flags (`CSI > flags u`) for non-colliding keybind presets when supported by the outer host terminal.

### Surfaces and Unofficial / Power-User Variations
* **TUI multiplexer:** Runs persistent terminal sessions inside a host terminal with declarative layouts and floating panes.
* **Built-in Web Client (PWA):** Uses WebSockets, token auth, and multiplayer remote cursors with clean, bookmarkable session URLs.
* **Coding Agent Inbox workflows:** Tracks parallel agents across tabs by state (`working`, `waiting`, `failed`).

---

## Architectural Trade-offs & Limitations

* **Baseline Memory Overhead:** Running Tokio plus an embedded Wasmtime runtime per session pushes baseline RAM to roughly ~80 MB per session, versus ~6 MB for `tmux`. Spawning dozens of isolated agent sessions compounds memory usage quickly.
* **Terminal-Inside-Terminal Friction:** Operating as a TUI multiplexer inside an external host terminal creates nested keybinding collisions, double-buffered cell rendering, and discourages nested multiplexing. It cannot render native GPU graphics, custom vector chrome, or in-process code editors outside escape-sequence limits.
* **Plugin ABI Churn:** The `zellij-tile` WASM plugin interface has introduced breaking changes across minor releases and carries a smaller plugin ecosystem than `tmux`/TPM.
* **No Agent Security Kernel:** Provides plugin-level UI permissions, yet lacks OS-level sandbox tiers (`Landlock`/microVM), host credential-injecting egress proxies, worktree DAG orchestration, or `Cedar`-verifiable tool authorization.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers persistent, multiplayer-capable client-server sessions over structured Protobuf IPC written in Rust.
* Pioneers sandboxed WASI UI plugins (`zellij-tile`) with declarative workspace layouts, floating panes, and discoverable keybind overlays.
* Adopts the Kitty keyboard protocol to reduce modifier collisions inside terminals that support it.

### How Sharbh Outperforms or Uses It
* **Native GPU/TUI multiplexer instead of nested TUI:** Sharbh runs `srx-pty` (`<15 MB` base RSS per daemon hosting multiple PTYs, rather than ~80 MB per session) directly behind a native GPU frontend (plus a single-layer `Ratatui` client over SSH). A deterministic Key Router cleanly separates PTY input from ADE commands without terminal-inside-terminal conflicts.
* **Isolated disposable `srx-wasm`:** Instead of embedding Wasmtime inside every session server, Sharbh centralizes `WASI 0.3` extension execution inside a single lazily spawned, disposable `srx-wasm` running `wasmtime 48.0.x` LTS (patched against late-2026 Cranelift CVEs) with strict `fuel` limits, linear-memory caps, `srx-wit` default-deny interfaces, and CAS FD execution.
* **Declarative layouts & multiplayer CRDT:** Workspace layouts live under `.srx/` as declarative config driving `taffy`-backed native panes and floating overlays. Multiplayer collaboration runs over `iroh` QUIC P2P + one selected CRDT engine (`loro`/`automerge`/`yrs` ADR) inside `srx-collab` rather than duplicating raw terminal streams.
* **Protocol skew & security:** `srx-pty` handles N-1 `proto_minor` skew across restarts, validates peer credentials + capability tokens on Unix domain sockets, and leaves `Cedar` policy, sandbox boundaries, and holdouts immutable outside plugin reach.

### Structural Weaknesses Sharbh Refuses to Inherit
* ~80 MB per-session RAM footprint caused by embedding Wasmtime and Tokio runtimes inside each multiplexer session.
* Nested terminal-inside-terminal double rendering, modal keybinding collisions, and inability to draw native GPU widgets or editors.
* Breaking plugin ABI churn between minor releases — Sharbh pins `wasmtime 48.0.x` LTS and versioned `srx-wit` contracts.
* Clean-room boundary: concepts from MIT Zellij are independently implemented across `srx-pty`, `srx-wasm`, and `srx-ui` without pulling Zellij's TUI frame multiplexer or modal keybind stack.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
