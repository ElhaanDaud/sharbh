# VelaTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Tauri 2 + Rust (`portable-pty`, `rusqlite`) + React/TS (`@xterm/xterm`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VelaTerm** (`vlinx-io/VelaTerm`)

---

## Core Concepts & Technical Mechanisms

* **Hierarchical Session Tree:** Organizes projects, collections, groups, and nested PTY/agent sessions in a persistent sidebar backed by bundled SQLite (`rusqlite`) with live per-session agent status tracking.
* **Cross-Session Agent IPC Primitives:** Exposes CLI verbs that let a running coding agent coordinate sibling and child sessions directly from the shell:
  * `vspawn`: Spawns a standalone child session (optionally bound to an isolated git worktree and model choice).
  * `vtell`: Sends messages, reports (`--report`), or steering directives (`--steer`) across sessions.
  * `vsearch`: Executes full-text search across historical session transcripts.
  * `vkb`: Integrates persistent project knowledge-base notes and code-graph context.
* **Hybrid Desktop Shell:** Built with Tauri 2 + Rust backend (`portable-pty` and `rusqlite`) driving a React 19 / TypeScript / Zustand / Tailwind CSS v4 frontend using `@xterm/xterm` v6 and CodeMirror (with an `electron/main.cjs` fallback entry present in `package.json`). Includes browser and companion mobile access paths.

---

## Architectural Trade-offs & Limitations

* **Webview & `xterm.js` Rendering Overhead:** Even under Tauri 2 rather than bundled Electron, rendering high-throughput terminal streams and editors through a system webview + `@xterm/xterm` adds DOM/IPC serialization latency, inconsistent cross-platform WebKit/WebView2 behavior, and higher RSS than a native GPU text grid.
* **PTY-Daemon Persistence Edge Cases:** Separating the backend PTY holder from the webview creates classic replay hazards: blind resize dimension mismatches between detached PTY and attached UI, alternate-screen buffer desynchronization during history replay, and IPC backpressure stalls under noisy builds. (Exact daemon process-isolation boundaries across all release modes could not be verified from public README excerpts alone.)
* **Permissive Cross-Session IPC Boundary:** Spawning child agents and passing steering messages via CLI helpers without Z3-verifiable authorization or OS mount/network isolation allows a compromised or prompt-injected session to escalate privileges or read secrets from peer sessions.
* **Dual-Stack Maintenance:** Pairing Rust backend crates with a React 19 + Zustand + CodeMirror frontend duplicates state management and build toolchains (Cargo + Node/npm).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves the utility of treating multi-agent sessions as a durable, searchable project tree backed by SQLite rather than flat anonymous tabs.
* Defines ergonomic, composable cross-session agent coordination verbs (`vspawn`, `vtell`, `vsearch`, `vkb`) that let planners delegate work to isolated worktree executors and query prior session transcripts.
* Uses permissive MIT-licensed Rust crates (`portable-pty`, `rusqlite`) for PTY management and local persistence.

### How Sharbh Outperforms or Uses It
* **Native GPU & TUI rendering:** Sharbh replaces Tauri/`@xterm/xterm`/CodeMirror with a single native pure-Rust UI layer (ADR-gated GPU frontend such as `gpui`/`rune`/`iced` plus `Ratatui` for SSH/CLI), eliminating webview IPC serialization and keeping terminal scrolling and editing under 16 ms frame budgets.
* **Authoritative crash-isolated PTY core:** `ade-pty-shim` owns each PTY inside an ordered single-actor loop (`portable-pty` + `alacritty_terminal`, optional `libghostty-vt` behind `VtBackend`), preventing blind-resize drift and alternate-screen desynchronization by emitting authoritative post-resize VT checkpoints before subsequent output bytes.
* **Hardened cross-session IPC in `ade-daemon`:** Clean-room replaces `vspawn`/`vtell`/`vsearch`/`vkb` with framed Unix-socket RPC on `ade-daemon` backed by SQLite WAL (`ade-kernel.db`, `ade-index.db` FTS5). Every child spawn uses APFS `clonefile`/Linux `FICLONE` CoW worktrees, single-lease claiming (`UNIQUE WHERE released_at IS NULL`), transactional `idempotency_key + request_sha256` dedup, and `Cedar`-checked capability attenuation so child sessions cannot exceed their parent's `Sandbox × Egress` tier.
* **Bounded RSS & zero Node toolchain:** `ade-daemon` stays `<50 MB` idle RSS and `ade-pty-shim` stays `<15 MB` base RSS, eliminating the webview process tree and `electron/main.cjs` split.

### Structural Weaknesses Sharbh Refuses to Inherit
* Webview/DOM-based terminal emulation (`@xterm/xterm`) and browser-bound IPC backpressure during high-volume build output.
* Dual Rust + React/TypeScript/Electron maintenance overhead and duplicate frontend/backend state trees.
* Unbounded ambient cross-session CLI permissions lacking `Cedar` `forbid`-overrides-`permit` checks, peer-credential socket checks, or OS egress airlocks.
* Clean-room boundary: concepts are independently reimplemented in pure Rust under `MIT OR Apache-2.0`.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
