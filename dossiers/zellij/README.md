# Zellij (`zellij-org/zellij`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [zellij-org/zellij](https://github.com/zellij-org/zellij) | [zellij.dev](https://zellij.dev)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** client-server multiplexer + **`wasmtime`** (`wasm32-wasip1` `zellij-tile` plugins) + KDL layouts + local IPC (`zellij pipe`, `zellij events`) + desktop/web clients
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zellij-org/zellij` | SPDX `MIT` | release `v0.46.1` | stars `36,754` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Nested sessions & Zen mode:** `v0.46.x` supports nested Zellij-in-Zellij, "No-UI Fullscreen" (Zen mode), `FocusLastPane`, stacked window resizing, and pinned floating panes.
* **Plugin loading:** Loads WASM plugins from local paths or remote web URLs behind explicit permission approval prompts.

---

## Core Concepts and Technical Mechanisms

* **Concurrent client-server engine:** Runs a centralized session server managing layouts, tabs, panes, PTYs, and multi-client connections with independent viewports, focus, and cursors per attached user.
* **WASM-first UI architecture (`zellij-tile`):** Even built-in chrome (status bar, tab bar, session manager, file picker) executes as sandboxed `wasm32-wasip1` plugins inside `wasmtime` rather than hardcoded monoliths.
* **Event-driven plugin API:** Plugins subscribe to typed `Event` variants (`ModeUpdate`, `TabUpdate`, `PaneUpdate`, `Key`, `Mouse`, `ActivePaneScroll`) and mutate state via host `Command` calls (`new_tab_unfocused`, scrollback reads, floating panes) gated by declared manifest permissions (`ReadApplicationState`, `RunCommands`, `ChangeApplicationState`).
* **Strong ABI backwards compatibility:** Maintains wire and plugin ABI stability so older compiled `.wasm` plugins continue running across newer Zellij hosts.
* **KDL declarative layouts:** Defines reproducible multi-pane, tab, and plugin layouts cleanly in human-readable KDL files.
* **Kitty graphics + Sixel scaling:** Scales inline Kitty and Sixel images dynamically across pane resizes, scrolling, and fullscreen toggles.
* **Unlock-first keybind preset (`0.41.0+`):** Avoids default modal `Ctrl+o` collisions with Vim and Neovim chords while offering an interactive wizard via `Ctrl+o` then `c`.
* **Pinned floating panes and stacking (`0.42.0+`):** Pins floating panes above tiled layouts (`Ctrl+p` then `i`), resizes stacked panes, and toggles Zen mode fullscreen.
* **Token-authenticated browser client (`0.43.0+`):** Serves multiplayer web sessions over HTTPS with bookmarkable auto-resurrecting session URLs and live `config.kdl` reload.
* **Hardened session cleanup (`v0.46.0`+):** Patched `CVE-2026-138334` path traversal in `delete_dead_session_and_reply` inside `zellij_exports.rs` while adding nested sessions and `FocusLastPane`.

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
* **`v0.46.0`–`v0.46.1` (Dec 2026):** Delivered nested sessions, Zen mode ("No-UI Fullscreen"), `FocusLastPane`, and the `CVE-2026-138334` path-traversal fix.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `MIT` pure-Rust multiplexer (`36,729` stars, `v0.46.1`) with discoverable UX, floating/stacked panes, and Zen mode. | Embedding `wasmtime` inside the core server for built-in bars raises baseline RSS and startup latency. |
| `zellij pipe`, `zellij events` JSON streaming, KDL layouts, and auto-resurrecting HTTPS web sessions. | `CVE-2026-138334` (`zellij_exports.rs` path traversal, fixed in `v0.46.0`) exposed host-export validation risk. |
| Permission-gated `wasm32-wasip1` plugin system (`zellij-tile`) with strong ABI backwards compatibility. | Default modal keybindings collide with Neovim/Emacs chords unless users select unlock-first presets. |
| Nested sessions, Kitty/Sixel image scaling, and multi-client independent viewports. | No integrated code editor, CoW worktrees, `Cedar` policy engine, native mobile app, or blind oracle. |

| Opportunities | Threats |
| :--- | :--- |
| Adopt KDL-style declarative layouts, `pipe`/`events` automation, and unlock-first ergonomics inside `srx-tui`. | Remote URL `.wasm` plugins expand supply-chain risk when users blindly grant `RunCommands` rights. |
| Keep `wasmtime` strictly isolated inside optional `srx-wasm` workers so `srx-pty` stays `<15 MB` base RSS. | Heavy resident WASM engine puts Zellij at an RSS disadvantage vs. C `tmux` or lean `srx-pty`. |
| Replace token-authenticated HTTPS browser views with zero-config `iroh` Ed25519 pairing across six surfaces. | Multi-agent ADEs (`orca`, `rex`, Sharbh) bundle PTY persistence directly with diff review and worktrees. |
| Upgrade binary manifest prompts into Z3-analyzable `Cedar` policies with canonicalized host paths. | Nested modal states and plugin breakage still add friction for terminal minimalists. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Replicate Zellij's discoverable layouts, pinned floating panes, and JSON `events`/`pipe` IPC inside `MIT` `srx-tui` + `srxd`.
* **WO (Weaknesses + Opportunities):** Keep `wasmtime` completely out of `srxd --no-default-features` and `srx-pty`; isolate plugins inside optional `srx-wasm` workers.
* **ST (Strengths + Threats):** Keep strong ABI versioning and non-colliding keybind presets while upgrading binary WASM grants to `Cedar` policies.
* **WT (Weaknesses + Threats):** Canonicalize every filesystem path across IPC/plugin exports to prevent `CVE-2026-138334`-class traversal bugs.

## Competitive Positioning and TCO

| Dimension | Zellij (`v0.46.1`) | Direct Rivals (`wezterm` / `rex`) | Sharbh (`srx-pty` / `srx-tui` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source core; \$0 license with self-hosted HTTPS web client. | `wezterm`: `MIT`. `rex`: proprietary free binary (`Undisclosed` future terms). | `MIT` pure-Rust core; \$0 license with zero SaaS dependency. |
| **Idle Footprint** | `Unmeasured` vs. `srx-pty` (`<15 MB`); resident `wasmtime` adds baseline RSS over C `tmux`. | `wezterm`: GUI + Lua 5.4. `rex`: closed `libghostty` daemon. | `<15 MB` `srx-pty` / `<50 MB` idle `srxd` with zero resident `wasmtime` in core. |
| **Offline / Air-Gap** | Full offline local multiplexer and LAN HTTPS web client. | Both run offline locally (`rex` remote via SSH/Tailscale). | Full air-gapped local + `iroh` P2P remote across six surfaces. |
| **Extensibility** | `wasm32-wasip1` (`zellij-tile`), KDL layouts, `zellij pipe`, `zellij events` JSON. | `wezterm`: Lua 5.4 scripts. `rex`: CLI verbs + `OSC 7501`. | Declarative TOML layouts, `srx-proto` IPC, `MCP`, and optional `WASI 0.3` `srx-wasm`. |
| **Governance / License** | `MIT` open-source (`zellij-org/zellij`, `36,729` stars). | `wezterm`: `MIT` (`NOASSERTION` classifier). `rex`: proprietary. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **SSH / Devbox Engineer** | Persist multi-pane layouts across disconnects with Neovim-safe keybindings and Kitty/Sixel images. | Must switch away from colliding modal defaults and pay resident `wasmtime` RSS tax. | Low: KDL layout intent maps cleanly to declarative TOML recipes. | Unlock-first `srx-tui` (`Ratatui`) + `<15 MB` `srx-pty` with zero `wasmtime` in core. |
| **Terminal Plugin Author** | Ship sandboxed extensions responding to pane/tab/key events without breaking on host upgrades. | Host-export path bugs (`CVE-2026-138334`) and coarse one-time `RunCommands` prompts. | Low: WASI concepts align directly with Sharbh's optional `srx-wasm` (`WASI 0.3`). | Isolated `srx-wasm` workers with Z3-checked `Cedar` policies and canonicalized paths. |
| **Remote Pair Programmer** | Share a live terminal session over a bookmarkable URL with auto-resurrection after restarts. | Relies on HTTPS web client without native iOS/Android apps or `iroh` hole-punching. | Low: zero SaaS account or proprietary server data to export. | Native `srx-mobile`, `srx-web` (`wasm32`), and Ed25519 `iroh` multiplayer pairing. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Zellij | Current Mitigation (`v0.46.1`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized user guesses web client URL or sends spoofed IPC command. | Token-authenticated HTTPS multiplayer web client. | Mutual Ed25519 `iroh` `NodeId` pairing and permissioned `UDS` `srx-proto` IPC. |
| **Tampering** | Malicious WASM plugin exploits path traversal in host exports (`CVE-2026-138334`). | Patched `delete_dead_session_and_reply` in `v0.46.0`. | Capability-scoped directory handles (`openat2`) and strict path canonicalization on all exports. |
| **Repudiation** | Scripted `zellij action` / `pipe` or plugin `RunCommands` mutates panes without provenance. | `zellij events` JSON stream; no persistent tamper-evident audit log. | Hash-chained `srx-audit` WAL binding IPC calls, commands, and `OTLP` traces. |
| **Information Disclosure** | Over-permissioned WASM plugin reads scrollback containing secrets via `ReadApplicationState`. | Explicit manifest permission prompt before loading plugin. | Fine-grained `Cedar` capability policies + redaction filters before plugin reads. |
| **Denial of Service** | Heavy plugin allocations or multi-client state diffing spike resident `wasmtime` server CPU/RAM. | Separate WASM sandbox instances per plugin. | Isolate `wasmtime` outside `srx-pty`/`srxd` with strict fuel/memory caps per `srx-wasm` worker. |
| **Elevation of Privilege** | Remote URL `.wasm` plugin granted `RunCommands` executes arbitrary host shell commands. | User approval dialog before plugin execution. | Run untrusted extensions inside `Tier2OsSandbox` with deny-by-default `Cedar` rules. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **WASM host-export path traversal (`CVE-2026-138334` class)** | Critical | Low | Dead-session deletion or filesystem access outside session dir. | Canonical path containment assertion failure. | Reject uncanonicalized paths fail-closed; enforce scoped `openat2` handles. |
| **Resident `wasmtime` inflates server RSS/CPU** | Medium | High | Higher idle memory across persistent remote devboxes. | Process RSS telemetry vs. minimalist PTY daemon. | Compile `srxd --no-default-features` without `wasmtime`; spawn `srx-wasm` lazily. |
| **Default modal chord hijacks Neovim/Emacs** | Low | High | Interrupted editing flow until user switches keybind preset. | User triggers unexpected multiplexer mode inside editor. | Ship non-colliding unlock-first leader key as the out-of-box default. |
| **Blindly trusted remote URL `.wasm` runs malware** | Critical | Medium | Compromised host files via granted `RunCommands` permission. | Plugin manifest check or unexpected child process spawn. | Require pinned SHA-256 digests and `Cedar`-scoped sandbox execution. |
| **Web client token leaked in shared bookmark/log** | High | Medium | Unauthorized observer attaches to active multiplayer session. | Unexpected attached client count in session UI. | Rotate tokens and prefer mutual Ed25519 `iroh` device pairing over bearer URLs. |
| **Server crash loses ephemeral unsaved pane output** | Medium | Low | Lost scrollback and interrupted build monitoring. | Broken client pipe and resurrect prompt. | Persist session manifests + scrollback ring checkpoints in `srxd` SQLite WAL. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SSH and devbox engineers seeking approachable multiplexing, terminal plugin authors targeting `wasm32-wasip1`, and remote pair programmers. Appeals to developers moving away from steep `tmux` setup costs. |
| **Positioning & Messaging** | Frames Zellij as a batteries-included Rust workspace multiplexer with discoverable UX, KDL layouts, pinned floating panes, and Zen mode. Emphasizes unlock-first keybinds (`Ctrl+o` then `c`) and bookmarkable HTTPS multiplayer sessions. |
| **Distribution & Acquisition Channels** | Driven by `36,754` GitHub stars (`zellij-org/zellij`, `v0.46.1`), `zellij.dev`, desktop `zellij terminal` wrappers, and package managers. Built-in HTTPS web client lowers friction for remote pairing demos. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT` with self-hosted HTTPS web sessions (\$0 license). No hosted SaaS tier or paid enterprise plan is disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developers start with zero-config interactive status bars and unlock-first presets, then codify team layouts in `config.kdl` or `--layout-string`. Automation expands via `zellij pipe` and `zellij events` JSON streams. |
| **Ecosystem, Partnerships & Moats** | Stable `zellij-tile` WASM plugin ABI and Kitty/Sixel scaling foster a reusable plugin ecosystem. Auto-resurrecting HTTPS URLs keep distributed debugging sessions sticky across restarts. |
| **Retention, Expansion & Risks** | Declarative KDL layouts and backward-compatible `.wasm` plugins drive retention. Resident `wasmtime` RSS overhead, `CVE-2026-138334` host-export traversal, risky remote URL `.wasm` grants, and lack of native mobile apps weaken expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target devbox operators paying resident `wasmtime` RSS taxes for built-in UI bars. Also target teams auditing `CVE-2026-138334`, URL `.wasm` `RunCommands` grants, or mobile gaps.
* **Migration & proof-of-value:** Map `config.kdl` layouts to declarative TOML recipes inside `srx-tui` (`Ratatui`) and `srx-pty` (`<15 MB` base target, `ADR-0002`, `FF-004`). Keep `srxd --no-default-features` free of `wasmtime` and isolate plugins in optional `srx-wasm` (`WASI 0.3`) workers.
* **Counter-messaging:** Keep Zellij's discoverable UX and `pipe`/`events` automation (`srx-proto`). Replace bearer web URLs and one-time prompts with `iroh` Ed25519 pairing, `openat2` path checks, `Cedar` rules, and `srx-audit` (`MIT`).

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
