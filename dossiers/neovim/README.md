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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nvim`, `--headless`, and `--listen` support scripting, automation, and headless RPC servers. |
| **TUI** | Full | Primary terminal surface launching in under `20 ms` over local shells and SSH. |
| **Desktop GUI** | Indirect | External clients (`Neovide`, `Goneovim`) attach over MessagePack-RPC. |
| **IDE** | Partial | Built-in `LSP`, `Tree-sitter`, and Lua plugins deliver IDE workflows inside terminals. |
| **Web** | None | No first-party browser runtime ships inside `neovim/neovim`. |
| **Mobile** | None | Accessible through terminal emulators only. |
| **Tablet** | None | Accessible through terminal emulators only. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Native LSP APIs (`v0.11+`):** `vim.lsp.config()` and `vim.lsp.enable()` configure and activate language servers directly without `lspconfig` setup boilerplate.
* **Headless RPC server:** `--headless --listen <addr>` exposes the full editor engine over MessagePack-RPC for remote UIs, tests, and agents.
* **Data-only server specs:** Community `nvim-lspconfig` supplies server definitions consumed natively through `vim.lsp.config`.

---

## Core Concepts and Technical Mechanisms

Neovim modernized modal Vim editing with asynchronous IO (`libuv`), embedded `LuaJIT` scripting, and a headless RPC architecture.

* **Composable modal grammar:** Combines operators, motions, text objects, marks, registers, and keyboard macros for fast keyboard-only editing.
* **Headless MessagePack-RPC:** Separates the editor engine from UI clients so terminals, GUIs, and test harnesses attach over one protocol.
* **Built-in `Tree-sitter` and `LSP`:** Ships incremental syntax parsing, structural queries, diagnostics, and native `vim.lsp.config` / `vim.lsp.enable` wiring in core.
* **Fast terminal launch:** Starts in under `20 ms` in SSH and headless sessions with low RAM use.

```mermaid
flowchart LR
    Ui["Terminal / GUI Client (Neovide)"] --> Rpc["MessagePack-RPC (--listen)"]
    Rpc --> Core["Neovim C Core (libuv)"]
    Core --> Lua["LuaJIT Runtime (init.lua)"]
    Core --> Ts["Tree-sitter Incremental Parser"]
    Core --> Lsp["Native LSP (vim.lsp.config / enable)"]
```

---

## Release Notes and Feature Evolution

* **`v0.11+` through `v0.13.0` (`pushed 2026-12-20`, `104,488` stars):** Replaced legacy `require('lspconfig').setup()` boilerplate with native `vim.lsp.config()` and `vim.lsp.enable()`, refined `LspAttach` autocommands, and expanded built-in `Tree-sitter` and MessagePack-RPC stability.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / API / Flag | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `init.lua` | LuaJIT startup script and keymaps | Typed `.srx/config.toml` |
| **Native LSP config** | `vim.lsp.config.<server>`, `vim.lsp.enable()` | `cmd`, `filetypes`, `root_markers`, `settings` | `srx-index` LSP registry |
| **Attach hook** | `LspAttach` autocommand | Sets buffer-local keymaps and completion | Native `srx-editor` LSP bindings |
| **Modal primitives** | Operators, motions, marks, registers, macros | Composable Vim editing grammar | Pure-Rust `srx-editor` modal mode |
| **RPC server flags** | `--headless`, `--listen` | Exposes MessagePack-RPC socket or TCP | Framed `srx-proto` UDS IPC |

---

## Developer Workflow Analysis

1. **Fast SSH launch:** Developer runs `nvim` in under `20 ms` on local workstations or remote SSH boxes.
2. **Native LSP wiring:** Developer declares `cmd`, `filetypes`, and `root_markers` in `init.lua` with `vim.lsp.config` and turns servers on via `vim.lsp.enable`.
3. **Modal macro loop:** Developer combines operators, text objects, registers, and macros for rapid structural refactors.
4. **Headless RPC attachment:** External GUIs or scripts attach with `--listen` to drive buffers over MessagePack-RPC.

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `104,488` GitHub stars (`neovim/neovim`, release `v0.13.0`, pushed `2026-12-20`).
* **Startup latency:** Launches in under `20 ms` on clean SSH/terminal configs; full plugin-stack RSS remains `Unmeasured` against `srx-editor` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** LuaJIT and Vimscript plugins inherit full user filesystem, process, and network privileges with zero `Cedar` or `WASI 0.3` confinement.
* **Legacy C core debt (pain point):** Large C codebase carries higher memory-safety risk than pure Rust.
* **Single-threaded UI stall (pain point):** Blocking synchronous Lua plugin calls freeze frames and keystroke latency.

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

## Primary Sources

* [neovim/neovim GitHub Repository](https://github.com/neovim/neovim)
* [Neovim LSP Configuration Docs](https://neovim.io/doc/user/lsp.html)
* [Neovim Releases (`v0.13.0`)](https://github.com/neovim/neovim/releases)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [Neovim AI Dossier](../neovim-ai/README.md)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)
* [ADR-0007: PTC and Extension Boundary](../../adr/0007-sandbox.md)
* [Design Directory Index](../README.md)
