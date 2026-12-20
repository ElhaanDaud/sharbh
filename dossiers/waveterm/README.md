# WaveTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [wavetermdev/waveterm](https://github.com/wavetermdev/waveterm)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go backend (`wavesrv`, `wsh`), Electron + React/TS, SQLite
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **WaveTerm** (`wavetermdev/waveterm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wavetermdev/waveterm` | SPDX `Apache-2.0` | release `v0.14.5` | stars `22,852` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Typed Modular Block Workspace:** Organizes tabs into resizable, fullscreen-toggleable tiles hosting heterogeneous block types — PTY terminals, inline file previews (Markdown, CSV tables, JSON trees, PDFs, images, audio/video), a code editor, an embedded web browser, and AI chat — persisted durably in SQLite (`waveterm.db`).
* **`wsh` Ephemeral Remote Agent:** A Go CLI helper (`wsh`) that opens UI widgets, transfers files (`wsh file`), and bootstraps an ephemeral remote agent over SSH so sessions survive Wi-Fi drops and laptop sleep cycles.
* **Declarative Sidebar Widgets (`widgets.json`):** Renders custom sidebar entries backed by CLI streams and icons.
* **Local-First Multi-Provider AI Context:** Operates without mandatory accounts, keeps secrets in OS keychains, and routes to OpenAI, Anthropic, Gemini, Azure, Perplexity, Ollama, and LM Studio while injecting active terminal scrollback and widget state into prompts.
* **Localhost Control Plane:** Connects the Electron frontend to the Go daemon (`wavesrv`) over `127.0.0.1` HTTP/WebSockets + JSON-RPC authenticated by `~/.waveterm/waveterm.authkey` (mode `0600`).

---

## Architectural Trade-offs & Limitations

* **Heavy Electron + Go Footprint:** Running Chromium/Electron alongside a persistent Go daemon (`wavesrv`) drives high baseline RAM and CPU usage that grows rapidly as rich preview, editor, and browser blocks accumulate.
* **PTY Serialization Bottleneck:** High-volume stdout traverses `PTY -> Go daemon -> WebSocket -> React IPC -> Chromium renderer`, creating stutter and sync-thread pressure compared with native GPU text grids.
* **Loopback Attack Surface:** Exposing `wavesrv` on `127.0.0.1` broadens the local same-user attack surface compared with Unix domain sockets enforcing kernel peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED`). Any local process able to read `waveterm.authkey` gains control-plane access.
* **Dual Source-of-Truth Desync:** Rapid layout mutations can drift between the Go SQLite state (`waveterm.db`) and the React frontend state tree.
* **Remote Bootstrap Limits:** Ephemeral `wsh` binary upload degrades on locked-down, read-only, or air-gapped SSH hosts where remote agent deployment is prohibited.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Extends terminal tabs into a durable, typed block workspace where PTYs, Markdown/CSV/PDF/media previews, editors, and AI panes coexist and persist in SQLite.
* Enables scriptable remote durability and file actions through a single `wsh` SSH helper without requiring vendor accounts.
* Supports both cloud APIs and local inference servers (Ollama, LM Studio) with terminal-scrollback context injection.

### How Sharbh Outperforms or Uses It
* **Native Rust typed block workspace:** Sharbh replaces Electron/React and Go with a single native Rust GPU surface (plus `Ratatui` over SSH) rendering typed blocks (PTY, `ropey` + Tree-sitter editor, structured diffs, Markdown/media/tabular previews via `duckdb` where enabled) directly from `srx-kernel.db` SQLite WAL — eliminating WebSocket/DOM serialization and dual state trees.
* **Unix-socket IPC instead of `127.0.0.1`:** All local frontend, worker, and CLI control traffic uses framed Unix domain sockets partitioned into `client`, `worker`, and `admin` endpoints validated by kernel peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`) and per-launch capability tokens — closing the loopback authkey exposure.
* **Lean remote SSH helper:** Sharbh builds a small static pure-Rust remote shim speaking the same framed RPC and `OSC 133`/`7501`/`7577` semantics over SSH stdin/stdout (falling back cleanly to standard `Ratatui` / plain PTY when remote binary upload is blocked by host policy).
* **Unified memory budget & local LLM broker:** `srxd` (`<50 MB` idle RSS) and `srx-pty` (`<15 MB` base RSS) replace the Electron + Go multi-process tree, while `srx-llm` manages local weights (`mistral.rs`, `llama-server`, `mlx-lm`) under a host-wide VRAM Resource Lease Broker.

### Structural Weaknesses Sharbh Refuses to Inherit
* Electron/Chromium baseline RAM overhead and WebSocket PTY rendering lag under bursty output.
* Loopback TCP (`127.0.0.1`) control-plane listeners authenticated solely by a flat file token (`waveterm.authkey`).
* Split SQLite (Go) vs. React state trees that desynchronize under rapid pane mutations.
* Clean-room boundary: despite permissive Apache-2.0 licensing, Sharbh reimplements the typed block and SQLite layout concepts in pure Rust without bundling Go or Electron code.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
