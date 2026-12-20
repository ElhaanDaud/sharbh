# Zellij (`zellij-org/zellij`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [zellij-org/zellij](https://github.com/zellij-org/zellij) | [zellij.dev](https://zellij.dev)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** client-server multiplexer + **`wasmtime`** (`wasm32-wasip1` `zellij-tile` plugins) + KDL layouts + local IPC (`zellij pipe`, `zellij events`) + desktop/web clients
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zellij-org/zellij` | SPDX `MIT` | release `v0.46.1` | stars `36,729` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zellij action`, `zellij pipe`, `zellij events` (JSON stream), `--layout-string`, and session management. |
| **TUI** | Full | Primary terminal multiplexer with discoverable keybindings, floating/stacked panes, and nested sessions. |
| **Desktop GUI** | Native | Ships multi-platform desktop terminal wrapper (`zellij terminal`) for Linux, macOS, and Windows. |
| **IDE** | None | Terminal multiplexer workspace; no built-in LSP code editor. |
| **Web** | Full | Built-in web client supports attaching to remote sessions over HTTPS. |
| **Mobile** | Partial | Mobile-friendly browser client layout; no dedicated native iOS/Android app. |
| **Tablet** | Partial | Accessible through the responsive HTTPS web client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **IPC automation:** `zellij pipe` streams structured data directly into named WASM plugins; `zellij events` streams JSON lifecycle events for headless scripts.
* **Nested sessions & Zen mode:** `v0.46.x` supports seamless nested Zellij-in-Zellij, "No-UI Fullscreen" (Zen mode), `FocusLastPane`, stacked window resizing, and pinned floating panes.
* **Plugin loading:** Loads WASM plugins from local paths or remote web URLs behind explicit permission approval prompts.

---

## Core Concepts and Technical Mechanisms

* **Concurrent client-server engine:** Runs a centralized session server managing layouts, tabs, panes, PTYs, and multi-client connections with independent viewports, focus, and cursors per attached user.
* **WASM-first UI architecture (`zellij-tile`):** Even built-in chrome (status bar, tab bar, session manager, file picker) executes as sandboxed `wasm32-wasip1` plugins inside `wasmtime` rather than hardcoded monoliths.
* **Event-driven plugin API:** Plugins subscribe to typed `Event` variants (`ModeUpdate`, `TabUpdate`, `PaneUpdate`, `Key`, `Mouse`, `ActivePaneScroll`) and mutate state via host `Command` calls (`new_tab_unfocused`, scrollback reads, floating panes) gated by declared manifest permissions (`ReadApplicationState`, `RunCommands`, `ChangeApplicationState`).
* **Strong ABI backwards compatibility:** Maintains wire and plugin ABI stability so older compiled `.wasm` plugins continue running across newer Zellij hosts.
* **KDL declarative layouts:** Defines reproducible multi-pane, tab, and plugin layouts cleanly in human-readable KDL files.
* **Kitty graphics + Sixel scaling:** Scales inline Kitty and Sixel images dynamically across pane resizes, scrolling, and fullscreen toggles.

```mermaid
flowchart LR
    Tui["Terminal / Web (HTTPS) / Desktop Clients"] --> Srv["Zellij Session Server (Rust)"]
    Cli["zellij action / pipe / events (JSON)"] --> Srv
    Srv --> Pty["Managed PTYs (Nested / Kitty / Sixel)"]
    Srv --> Wasm["wasmtime Host (zellij-tile Plugins)"]
```

---

## Release Notes and Feature Evolution

* **`0.41.0` (Nov 2024):** Shipped the non-colliding unlock-first keybind preset, live `config.kdl` reload, Kitty keyboard protocol support, and a built-in plugin manager.
* **`0.42.0` (Mar 2025):** Added stacked pane resize, pinned floating panes (`Ctrl+p` then `i`), and the refactored KDL theme specification.
* **`0.43.0` (Aug 2025):** Introduced the browser web client, token-authenticated multiplayer, bookmarkable auto-resurrecting session URLs, bulk multi-pane actions, compact-bar tooltips, and the `stack` action.
* **`v0.46.0`–`v0.46.1` (Dec 2026):** Delivered seamless nested sessions, Zen mode ("No-UI Fullscreen"), `FocusLastPane`, and the `CVE-2026-138334` path-traversal fix.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `config.kdl` (live-reloaded) | Interactive config wizard via `Ctrl+o` then `c` | Typed TOML `ConfigLayer` (hot-reloaded) |
| **Keybind preset** | Unlock-first preset | Avoids Vim/Neovim `Ctrl+o` collision | Non-colliding `srx-tui` leader chord |
| **Pinned float toggle** | `Ctrl+p` then `i` | Pins a floating pane above tiled panes | `srx-ui` pinned overlay pane |
| **Layouts & resurrection** | KDL layouts, `--layout-string` | Session serialization and auto-resurrecting web URLs | `srxd` declarative layout + crash restore |
| **Pane stacking & Zen** | `stack` action / CLI, Zen mode | Stacks panes and toggles no-UI fullscreen | `srx-tui` / `srx-ui` focus stack |
| **IPC automation** | `zellij pipe`, `zellij events` | Streams data into WASM plugins and emits JSON lifecycle events | `srxd` typed IPC + event stream |
| **Plugin permissions** | WASM manifest grants | `ReadApplicationState`, `RunCommands`, `ChangeApplicationState` | Canonicalized `srx-wasm` + `Cedar` rules |

---

## Developer Workflow Analysis

1. **Non-colliding modal setup:** Developer opens the interactive wizard (`Ctrl+o` then `c`) and picks the unlock-first preset so terminal bindings stop hijacking Neovim chords.
2. **Declarative workspace launch:** Developer starts a project from a versioned `config.kdl` layout (or `--layout-string`) with tiled editors, floating log panes (`Ctrl+p` then `i`), and stacked builds.
3. **Browser attach and resurrection:** Developer shares a token-authenticated HTTPS URL for remote inspection or multiplayer pairing, while session serialization restores pane state after restarts.
4. **Scripted plugin automation:** Developer wires CI or agent scripts to `zellij pipe` and `zellij events` JSON streams to spawn tabs and inspect status without manual keystrokes.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `36,729` GitHub stars (`zellij-org/zellij`, `v0.46.1`, pushed `2026-12-18`).
* **CPU/RSS trade-off vs. `tmux`:** Embedding `wasmtime` and multi-client state diffing increases baseline RAM and CPU overhead relative to minimalist C `tmux` or `screen`; exact idle RSS vs. Sharbh `srx-pty` (`<15 MB`) remains `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** WASM plugins execute inside `wasmtime` memory isolation behind explicit permission grants (`ReadApplicationState`, `RunCommands`). Child shells inherit full host user privileges.
* **Disclosed CVE (`CVE-2026-138334`):** Path traversal vulnerability inside the WASM plugin host (`delete_dead_session_and_reply` in `zellij_exports.rs`) allowed escaping expected session directories. Patched in `v0.46.0`.
* **Remote WASM plugin loading (pain point):** Loading third-party `.wasm` plugins over URLs expands supply-chain risk if users grant broad `RunCommands` permissions blindly.
* **Keybinding collision friction (pain point):** Heavy default modal keybindings can collide with editors (`Neovim`/`Emacs`) unless switched to locked/unlock-first presets.
* **Embedding `wasmtime` overhead (pain point):** Keeping a full WASM engine resident inside every mux server inflates baseline memory and cold-start footprint.

---

## Architectural Trade-offs and Limitations

* **Resident `wasmtime` tax in core server:** Running built-in UI bars inside `wasmtime` wastes RSS and startup latency compared to native Rust UI widgets + isolated optional `srx-wasm`.
* **Host-boundary path validation bugs:** `CVE-2026-138334` shows how host exports exposed to WASM must canonicalize and confine every filesystem path.
* **No integrated code editor, VCS, or agent policy layer:** Terminal multiplexer only — lacks `ropey` editing, CoW worktrees, `Cedar` gating, and blind `srx-oracle` verification.
* **No native mobile app or `iroh` P2P:** Relies on HTTPS web client rather than native `srx-mobile` + Ed25519 `NodeId` pairing.

---

## How Sharbh Surpasses or Uses This

### What Makes Zellij Effective Today

* Proves discoverable modal ergonomics, floating/stacked panes, KDL layouts, `zellij pipe` IPC, and `zellij events` JSON streaming make multiplexing approachable.
* Shows practical permission-gated `wasm32-wasip1` plugin extensibility under `MIT`.

### How Sharbh Outperforms or Uses It

* **Zero-`wasmtime` core daemon (`srxd` + `srx-pty`):** Keeps `wasmtime` strictly isolated inside optional `srx-wasm` workers — never inside `srxd --no-default-features` or `srx-pty` (`<15 MB` base RSS) (`ADR-0002`, `FF-004`).
* **Hardened host exports & `Cedar` policy:** Canonicalizes every path across plugin/IPC boundaries (blocking `CVE-2026-138334`-class traversal) and enforces Z3-analyzable `Cedar` policies instead of one-time binary permission prompts.
* **Six-surface native ADE:** Pairs SSH `Ratatui` TUI (`srx-tui`) with native `gpui` Desktop, `wasm32` Web, `srx-mobile` (iOS/Android), TV, `srx-editor`, CoW worktrees, and blind `srx-oracle` gates. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `wasmtime` into the base PTY/session daemon for built-in tab/status bars.
* Uncanonicalized host path arguments inside plugin export handlers (`CVE-2026-138334`).
* Modal default keybindings that hijack editor chords inside terminal panes.

---

## Primary Sources

* [Zellij GitHub Repository](https://github.com/zellij-org/zellij)
* [Zellij Official Documentation](https://zellij.dev/documentation/)
* [Zellij Releases (`v0.46.1`)](https://github.com/zellij-org/zellij/releases)
* [VulDB — CVE-2026-138334](https://vuldb.com)

---

## Cross-References

* [WezTerm Dossier](../wezterm/README.md)
* [Alacritty Dossier](../alacritty/README.md)
* [Warp Dossier](../warp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
