# WaveTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [wavetermdev/waveterm](https://github.com/wavetermdev/waveterm)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go backend (`wavesrv`, `wsh`, `waveshell`), Electron + React/TypeScript frontend, SQLite (`waveterm.db`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **WaveTerm** (`wavetermdev/waveterm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wavetermdev/waveterm` | SPDX `Apache-2.0` | release `v0.14.5` | stars `22,852` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

WaveTerm (`v0.14.5`) merges a persistent terminal multiplexer, inline rich file previews, web browser, editor, and AI chat inside a SQLite-backed block workspace driven by Go (`wavesrv`) and Electron.

* **Typed modular block workspace:** Arranges tabs into resizable, zoomable tiles hosting PTYs, Markdown/CSV/JSON/PDF/media previews, a code editor, an embedded browser, and AI panes stored in `waveterm.db`.
* **Local backend daemon (`wavesrv`):** Runs PTY lifecycle, SQLite persistence, and remote `waveshell` SSH connections separately from the Electron window process.
* **Loopback authkey control plane:** Binds HTTP/WebSocket JSON-RPC endpoints on `127.0.0.1`, authenticating requests via `X-AuthKey` loaded from `~/.waveterm/waveterm.authkey` (mode `0600`).
* **Wave Shell CLI (`wsh`):** Bridges terminal shells to GUI blocks (`wsh edit`, `wsh web open`), cross-host transfers (`wsh file` with `wsh://local/~/` URIs), persistent shared variables (`wsh setvar`), and piped AI prompts (`wsh ai`).
* **Durable SSH remote helper (`waveshell`):** Uploads an ephemeral Go helper over SSH so terminal sessions survive laptop sleep cycles and Wi-Fi reconnects.
* **Declarative sidebar widgets (`widgets.json`):** Extends the widget bar via `<WAVETERM_HOME>/config/widgets.json` (editable via `wsh editconfig widgets.json`) for project launchers and CLI monitors.
* **Account-free multi-provider AI:** Reads OS keychains to route terminal scrollback and block context to OpenAI, Anthropic, Gemini, Azure, Perplexity, Ollama, and LM Studio without mandatory cloud logins.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `wsh` controls GUI blocks, files (`wsh file`), shared vars (`wsh setvar`), configs, and AI pipes (`wsh ai`). |
| TUI | None | Graphical Electron desktop blocks only; no standalone full-screen TUI client. |
| Desktop GUI | Full | Flagship Electron + React/TypeScript app backed by local Go `wavesrv` daemon. |
| IDE | Partial | Embeds a lightweight code-editor block inside tabs rather than shipping VS Code/JetBrains extensions. |
| Web | Partial | Embeds Chromium web-browser blocks inside workspace tiles; not a hosted browser IDE. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config home override:** `WAVETERM_HOME` relocates `waveterm.db`, `waveterm.authkey`, and `config/widgets.json` from `~/.waveterm/`.
* **Loopback header auth:** `X-AuthKey` carries the UUID stored inside `waveterm.authkey` (`0600`) for every HTTP and WebSocket RPC sent to `wavesrv`.
* **Pipe-to-AI shortcut:** `ls -la | wsh ai - "analyze these files"` feeds live shell stdout straight into WaveTerm's AI pane.
* **Cross-host file URI:** `wsh file` transfers files seamlessly across local and SSH targets using `wsh://local/~/` path prefixes.

---

## Architecture

```mermaid
flowchart LR
  UI["Sharbh Native GPU Surface / Ratatui SSH"] --> UDS["Partitioned UDS (client / worker / admin)"]
  UDS --> Auth["SO_PEERCRED / LOCAL_PEERCRED + Cap Token"]
  Auth --> Daemon["srxd (under 50 MB) + srx-pty (under 15 MB)"]
  Daemon --> DB["srx-kernel.db (SQLite WAL Single Source)"]
  Daemon --> Shim["Pure-Rust SSH Shim (OSC 133 / 7501 / 7577)"]
  Daemon --> LLM["srx-llm (Resource Lease Broker)"]
```

* Native GPU rendering plus Unix-socket peer credentials remove both the Electron/WebSocket serialization lag and the `127.0.0.1` `authkey` exposure.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,852` GitHub stars, release `v0.14.5`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`wavetermdev/waveterm`).
* **Multi-process weight:** Combines Chromium/Electron renderer processes with a resident Go `wavesrv` daemon and SQLite state, raising idle RSS well above `<50 MB` Rust daemons.
* **Benchmark note:** Sharbh contains no measured high-throughput PTY frame-time comparison between Electron WebSocket IPC and native GPU text grids.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Electron + Go RSS:** Adding preview, editor, and browser blocks compounds Chromium renderer RAM alongside Go `wavesrv`.
* **PTY serialization pipeline:** High-volume stdout traverses PTY, Go daemon, WebSocket, React IPC, and Chromium DOM — causing lag compared with GPU grids.
* **Loopback `127.0.0.1` exposure:** Any same-user process able to read `~/.waveterm/waveterm.authkey` can issue privileged `wavesrv` RPCs; Unix sockets with OS peer credentials tighten that boundary.
* **Dual state desync:** Rapid pane mutations can drift between `waveterm.db` (Go) and React's frontend state tree.
* **Locked-down SSH hosts:** Uploading `waveshell` binaries fails on read-only, policy-locked, or air-gapped remote hosts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Durable SQLite-backed typed block layout unifying PTYs, rich file previews, editors, browsers, and AI panes inside one desktop workspace.
* Clean `wsh` CLI bridging shell pipelines, file transfers, and shared session state without mandatory vendor accounts.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust typed blocks:** Renders PTYs, `ropey` + Tree-sitter editors, structured diffs, and Markdown/media/tabular previews directly from `srx-kernel.db` SQLite WAL — zero Electron, Go, or WebSocket lag.
* **Hardened Unix-socket IPC:** Replaces `127.0.0.1` HTTP/`authkey` listeners with partitioned `client`/`worker`/`admin` Unix sockets verified by `SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID` and per-launch capability tokens.
* **Graceful SSH shim:** Uses a tiny static pure-Rust helper speaking `OSC 133`/`7501`/`7577` over SSH stdin/stdout, falling back cleanly to `Ratatui` or plain PTYs when remote binary upload is blocked.
* **Bounded RSS and VRAM broker:** `srxd` (`<50 MB` idle) and `srx-pty` (`<15 MB` base) coordinate local weights (`mistral.rs`, `llama-server`, `mlx-lm`) under one Resource Lease Broker.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Electron/Chromium memory overhead or WebSocket PTY rendering lag.
* No `127.0.0.1` control-plane listener protected solely by a flat `waveterm.authkey` file.
* No split Go SQLite vs React state trees drifting under rapid layout updates.

---

## Primary Sources

* [wavetermdev/waveterm GitHub repository](https://github.com/wavetermdev/waveterm)
* [WaveTerm official documentation](https://docs.waveterm.dev/)
* [wsh CLI command reference](https://docs.waveterm.dev/wsh)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
