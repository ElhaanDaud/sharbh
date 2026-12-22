# Neovim (`neovim/neovim`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source Repository:** `https://github.com/neovim/neovim`
* **Access and License:** Open-source **`Apache-2.0`** (with legacy Vim charityware portions)
* **Language / Stack:** C core, `libuv`, `LuaJIT`, MessagePack-RPC, `Tree-sitter`, and built-in `LSP` client
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neovim/neovim` | SPDX `NOASSERTION` | release `v0.13.0` | stars `104,509` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Native LSP wiring (`v0.11+`–`v0.13.0`):** Configures servers directly with `vim.lsp.config()` and `vim.lsp.enable()` (`cmd`, `filetypes`, `root_markers`, `settings`) instead of legacy `lspconfig` setup boilerplate.
* **Buffer-local `LspAttach` hooks:** Binds completion, diagnostics, and navigation keymaps cleanly per buffer when language servers attach.
* **Data-only community specs:** Reads declarative server metadata from `nvim-lspconfig` without running heavy setup wrappers.
* **Headless automation flags:** Drives tests, scripts, and remote GUIs (`Neovide`, `Goneovim`) through `--headless --listen <addr>`.
* **Async IO loop (`libuv`):** Decouples terminal IO, timers, and RPC sockets atop `libuv` even though synchronous `LuaJIT` calls still run on the main thread.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Iconic `Apache-2.0` modal editor (`104,488` stars, `v0.13.0`) launching in under `20 ms` over SSH. | Large legacy C core carries higher pointer/buffer memory-safety risk than pure Rust. |
| Composable operators, motions, marks, registers, macros, and headless MessagePack-RPC (`--listen`). | Unsandboxed `LuaJIT` and Vimscript plugins inherit full user filesystem, process, and network access. |
| Built-in `Tree-sitter`, `LSP`, native `vim.lsp.config()`, `vim.lsp.enable()`, and `LspAttach` hooks. | Blocking synchronous `LuaJIT` plugin calls run on the main thread and freeze UI frames. |
| Headless client-server split lets `Neovide`, `Goneovim`, tests, and scripts drive one engine. | Lacks Task DAG orchestration, local LLM routing, `srx-oracle` holdouts, PTY mux, and P2P collab. |

| Opportunities | Threats |
| :--- | :--- |
| Reimplement composable modal grammar cleanly in pure-Rust `srx-editor` atop `MIT` `ropey` (`ADR-0004`). | AI-native ADEs pull developers seeking integrated diffs, worktrees, and agent supervision. |
| Extend the headless-engine principle across CLI/TUI, GPU desktop, `wasm32`, mobile, and tablet via `srx-proto`. | Supply-chain compromise in any single third-party Lua plugin exposes full host credentials. |
| Replace unsandboxed `LuaJIT` plugins with capability-scoped `WASI 0.3` and confined `psychoscript` PTC. | Legacy Vimscript compatibility debt slows modernization and deep multi-threading. |
| Attract SSH-first power users wanting `<20 ms` launch speed paired with native agent guardrails. | Unbounded plugin-stack RSS (`Unmeasured`) erodes clean-config startup advantages. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Reimplement Neovim's modal grammar, macros, and headless split inside pure-Rust `MIT` `srx-editor` + `srx-proto` across five surfaces.
* **WO (Weaknesses + Opportunities):** Replace legacy C core and unsandboxed `LuaJIT` with `ropey`, typed `.srx/config.toml`, and `WASI 0.3` (`srx-wasm`) plugins.
* **ST (Strengths + Threats):** Match sub-`20 ms` SSH responsiveness inside `srx-tui` while adding Task DAGs, CoW worktrees, and blind `srx-oracle` gates.
* **WT (Weaknesses + Threats):** Never run arbitrary third-party plugins on the main UI thread or with ambient host credentials.

## Competitive Positioning and TCO

| Dimension | Neovim (`v0.13.0`) | Direct Rivals (`helix` / `vscode-copilot-agent`) | Sharbh (`srx-editor` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` + charityware portions; \$0 license with DIY plugin upkeep. | `helix`: `MPL-2.0`. `vscode-copilot`: `MIT` client (archived) + paid cloud. | `MIT` pure-Rust core; zero license fee and built-in ADE stack. |
| **Idle Footprint** | `<20 ms` clean SSH launch; full plugin-stack RSS `Unmeasured`. | `helix`: Rust TUI (`Unmeasured` RSS). VS Code: heavy Electron. | `<16 ms` keystroke budget + `<50 MB` idle `srxd` across surfaces. |
| **Offline / Air-Gap** | 100% offline local and SSH editing. | `helix`: 100% offline. Copilot: cloud-bound inference. | 100% offline editing plus local `srx-llm` and `srx-index`. |
| **Extensibility** | `LuaJIT` (`init.lua`), Vimscript, MessagePack-RPC, `nvim-lspconfig`. | `helix`: Steel fork only. VS Code: Node extensions. | Capability-scoped `WASI 0.3` (`srx-wasm`), `MCP`, and `SKILL.md`. |
| **Governance / License** | `Apache-2.0` + legacy Vim charityware (`neovim/neovim`, `104,488` stars). | `helix`: `MPL-2.0`. VS Code binary: proprietary. | `MIT` core repo with zero C Vim core or copyleft linkage. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **SSH Modal Power User** | Edit fast over SSH in `<20 ms` using operators, motions, marks, registers, and macros. | Must glue `tmux`, AI plugins, and diff reviewers manually with no sandbox. | Medium: custom `init.lua` configs and muscle-memory macros. | Pure-Rust `srx-editor` modal mode + `<15 MB` `srx-pty` + built-in ADE. |
| **Plugin-Heavy Developer** | Customize LSP, completion, and workflows cleanly without frame freezes. | Blocking Lua calls stall main thread and plugins share host creds. | Medium: plugin ecosystem breadth slows switching away from Lua. | Async `WASI 0.3` `srx-wasm` plugins + typed `.srx/config.toml`. |
| **Security-Focused Team** | Allow terminal editing on sensitive repos without unrestricted plugin code execution. | Zero `Cedar` or `WASI` boundary around third-party Lua/Vimscript plugins. | Low: standard LSP servers and `.agents/` rules move cleanly. | Fail-closed `Cedar` + `WASI 0.3` capability gates + `srx-sandbox`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Neovim | Current Mitigation (`v0.13.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo supplies project config or hijacks `--listen` TCP/RPC socket. | Explicit opt-in flags (`--listen`) and local socket setup. | Authenticated permissioned `UDS` `srx-proto` IPC; fail-closed repo trust gate. |
| **Tampering** | Compromised `LuaJIT` plugin alters source files or editor mappings silently. | No built-in plugin capability wall; trusts user-installed plugins. | `WASI 0.3` capability grants (`srx-wasm`) + pinned `CAS` digests. |
| **Repudiation** | Unattended headless RPC script edits buffers with zero audit lineage. | Undo history inside local session only. | Hash-chained `srx-audit` WAL binding IPC mutations and `ChangeId`s. |
| **Information Disclosure** | Third-party plugin reads `.env`, SSH keys, or exfiltrates buffers directly. | None; plugins inherit full host user privileges. | Deny ambient secrets/network by default inside `srx-wasm` and `srx-sandbox`. |
| **Denial of Service** | Blocking synchronous Lua plugin call freezes UI frame and input loop. | Async `libuv` IO for core sockets, single-threaded Lua execution. | Out-of-process `srx-wasm` workers with CPU `fuel` and memory ceilings. |
| **Elevation of Privilege** | Legacy C memory bug or malicious Vimscript/Lua executes host commands. | Ongoing upstream C fixes; plugins run unsandboxed as user. | Pure-Rust `ropey` core + `Tier2OsSandbox` + `Cedar` policy gates. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Malicious Lua plugin exfiltrates host keys** | Critical | Medium | SSH keys, `.env` secrets, and repo files compromised. | Outbound egress monitor or plugin audit finding. | Isolate extensions inside `srx-wasm` (`WASI 0.3`) with default-deny net. |
| **Synchronous Lua plugin freezes UI thread** | Medium | High | Missed keystrokes and sluggish editing during heavy tasks. | Frame-time spike over `16 ms` budget. | Execute extensions out of process with `fuel`/timeout preemption. |
| **Legacy C memory bug crashes editor** | High | Low | Lost unsaved buffer edits inside active session. | Crash signal / segfault log. | Build core natively in memory-safe Rust (`ropey` + `srx-editor`). |
| **Exposed `--listen` RPC accepts local hijack** | High | Low | Unauthenticated local process runs arbitrary editor commands. | Unexpected socket bind or open-port check. | Bind strictly to permissioned `0600` `UDS` / Named Pipe (`srx-proto`). |
| **Plugin-stack drift breaks `init.lua` on bump** | Medium | High | Broken LSP or completion after Neovim minor update. | Startup Lua error traceback. | Ship batteries-included typed `.srx/config.toml` + `srx-index` LSP. |
| **Missing agent control plane slows reviews** | Low | High | Manual switching between terminal, Git, and external agents. | Workflow friction across separate tools. | Unify modal editor, CoW worktrees, `srx-pty`, and `Refinery` in one ADE. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SSH-first modal power users, systems engineers, and plugin builders who value `<20 ms` terminal launch speed and keyboard-only editing. |
| **Positioning & Messaging** | Positions Neovim (`v0.13.0`, `104,509` stars) as an extensible `Apache-2.0` modal editor uniting `libuv`, `LuaJIT`, `Tree-sitter`, native `LSP`, and MessagePack-RPC. |
| **Distribution & Acquisition Channels** | Spreads organically via GitHub (`neovim/neovim`), OS package managers, `nvim-lspconfig`, `Neovide`/`Goneovim` GUIs, and community `init.lua` configs. |
| **Pricing, Packaging & Monetization** | Ships `Apache-2.0` (with legacy Vim charityware portions, SPDX `NOASSERTION`) at `$0` license cost; commercial pricing is not applicable (`$0`). |
| **Sales Motion & Adoption Loop** | Uses developer craft adoption: launch `nvim` over SSH, wire `vim.lsp.config()`/`vim.lsp.enable()`, customize `init.lua`, and attach GUIs via `--listen`. |
| **Ecosystem, Partnerships & Moats** | Sustains a deep moat via `LuaJIT` plugin breadth, `nvim-lspconfig` server definitions, muscle-memory macros, and headless MessagePack-RPC client decoupling. |
| **Retention, Expansion & Risks** | Retains modal veterans strongly; `init.lua` plugin drift, blocking `LuaJIT` UI stalls, unsandboxed plugins, and missing agent/worktree primitives create ADE friction. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target SSH power users gluing `tmux`, AI plugins, and diff tools manually, plus security teams auditing unsandboxed `LuaJIT` plugins.
* **Migration & proof-of-value motion:** Preserve modal operators, motions, marks, and macros inside `MIT` `srx-editor` (`ropey`, `ADR-0004`), `<15 MB` `srx-pty`, and `srx-tui` (`<20 ms` target). Move extensions into `WASI 0.3` (`srx-wasm`) and `Tier2OsSandbox` + `Cedar` (`ADR-0007`) with `Refinery`.
* **Counter-messaging:** Legacy C cores and main-thread `LuaJIT` plugins risk frame freezes and ambient secret leaks; Sharbh delivers Neovim's modal speed in memory-safe Rust with native ADE worktrees.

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
