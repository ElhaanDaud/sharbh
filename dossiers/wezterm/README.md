# WezTerm (`wezterm/wezterm`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [wezterm/wezterm](https://github.com/wezterm/wezterm) | [wezterm.org](https://wezterm.org)
* **Access & License:** Open-source, **MIT** *(GitHub classifier reports `NOASSERTION` due to bundled assets/subcrates)*
* **Language / Stack:** **Rust** (`wezterm-mux-server`, `wezterm-term`, `portable-pty`, `wgpu`/OpenGL, **Lua 5.4** config, `rcgen` TLS PKI)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wezterm/wezterm` | SPDX `NOASSERTION` | release `20240203-110809-5046fc22` | stars `29,947` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wezterm cli` controls panes, tabs, splits, text injection, and workspace layout over IPC. |
| **TUI** | Partial | Headless `wezterm-mux-server` runs over SSH/Unix/TLS; GUI clients attach graphically. |
| **Desktop GUI** | Native (`wgpu`/GL) | Cross-platform GPU terminal across macOS, Linux (X11/Wayland), FreeBSD, and Windows. |
| **IDE** | None | Terminal and multiplexer only; no integrated editor or LSP client. |
| **Web** | None | No `wasm32` browser client shipped. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Four mux domains:** Separates **Local**, **Unix** (local `wezterm-mux-server` socket), **SSH** (auto-spawns remote mux server), and **TLS** (TCP + mutual-TLS PKI via `rcgen`).
* **Server-side Lua hooks:** `wezterm.on('mux-startup', ...)` and `wezterm.mux` script initial panes, splits, and workspaces on server start.
* **Calendar versioning:** Tagged release snapshots (`20240203-110809-5046fc22`) lag continuous nightly builds and active `main` commits (`pushed 2026-12-18`).

---

## Core Concepts and Technical Mechanisms

* **Decoupled `wezterm-mux-server`:** Separates PTY ownership, scrollback, tabs, panes, and workspace layout into a headless Rust daemon so multiple GUI clients attach and detach without killing active shells.
* **Custom binary mux protocol:** Streams resize events, PTY bytes, clipboard sync, and pane control messages asynchronously over Unix sockets, SSH channels, or mutual-TLS TCP streams.
* **Automated TLS PKI (`rcgen`):** Generates local self-signed Certificate Authorities plus client/server certs (`pem_ca`, `pem_private_key`) to authenticate remote TLS mux attachments.
* **Embedded Lua 5.4 runtime:** Powers dynamic theming, keytables, status bars, and `mux-startup` layout scripts. Server-side `wezterm.lua` governs terminal emulation settings on remote mux hosts.
* **Reusable Rust crates (`portable-pty`):** WezTerm's `portable-pty` crate became the ecosystem standard for cross-platform Unix PTY / Windows `ConPTY` spawning in pure Rust (used by `opencode-pty` and Sharbh `srx-pty`).
* **Rich graphics & fonts:** Supports Sixel, iTerm2 (`OSC 1337`), Kitty graphics, HarfBuzz shaping, and font ligatures natively.

```mermaid
flowchart LR
    Gui["WezTerm GUI Client (wgpu / OpenGL)"] --> Local["Local Domain"]
    Gui --> Unix["Unix Socket Domain"]
    Gui --> Ssh["SSH Domain (Remote Mux)"]
    Gui --> Tls["TLS Domain (Mutual PKI / rcgen)"]
    Unix --> Mux["wezterm-mux-server (portable-pty)"]
    Ssh --> Mux
    Tls --> Mux
```

---

## Release Notes and Feature Evolution

* **Last stable tag (`20240203-110809-5046fc22`):** Established the four mux domains (`Local`, `Unix`, `SSH`, `TLS`), Lua 5.4 configuration, Sixel/Kitty graphics, and `portable-pty`.
* **Active `main` and nightlies (`pushed 2026-12-18`):** Added SSH agent forwarding controls (`mux_enable_ssh_agent`, `default_ssh_auth_sock`) for mux domains.
* **Windows TLS and Quick Select updates:** Improved TLS `libssh` reliability on Windows and broadened default Unix path matching inside Quick Select.
* **Release-cadence gap:** Nearly three years separate the last stable tag from nightly fixes, pushing power users onto rolling builds.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Config file** | `~/.config/wezterm/wezterm.lua` (Windows: `%USERPROFILE%\.config\wezterm\wezterm.lua`) | Live-reloaded Lua 5.4 script | Typed TOML `ConfigLayer` (non-executable) |
| **Mux domains** | `unix_domains`, `ssh_domains`, `tls_domains` | `Local`, `Unix`, `SSH`, `TLS` (`rcgen` PKI) | `srx-pty` + `iroh` P2P domains |
| **SSH agent forwarding** | `mux_enable_ssh_agent`, `default_ssh_auth_sock` | Nightly mux SSH forwarding options | Explicit `srx-sandbox` agent socket gate |
| **Modal key tables** | `config.key_tables`, `ActivateKeyTable`, `PopKeyTable` | Named keybinding modes inside Lua | Declarative `srx-tui` / `srx-ui` key maps |
| **Copy Mode** | `ActivateCopyMode` (`CTRL-SHIFT-X`) | `h/j/k/l` move, `v` select, `y` yank | Native keyboard selection in `srx-ui` |
| **Quick Select** | `QuickSelect` badge overlay | One-chord copy for URLs and Unix paths | Hint-badge picker in `srx-ui` / `srx-tui` |
| **Startup hooks** | `wezterm.on('mux-startup', ...)`, `wezterm.mux` | Server-side Lua layout bootstrap | Declarative workspace recipe |

---

## Developer Workflow Analysis

1. **Remote mux attachment:** Developer configures `ssh_domains` or `tls_domains` in `wezterm.lua` (with `mux_enable_ssh_agent` on nightlies) so GUI windows reattach cleanly to remote `wezterm-mux-server` sessions.
2. **Lua-scripted startup layout:** On daemon boot, `mux-startup` creates project tabs, splits, and initial commands through `wezterm.mux`.
3. **Keyboard-only copy flow:** Developer presses `CTRL-SHIFT-X` to enter Copy Mode (`h/j/k/l`, `v`, `y`) or triggers `QuickSelect` to copy build errors and Unix file paths without a mouse.
4. **Modal command tables:** Developer defines custom resize or pane-navigation key tables with `ActivateKeyTable` and exits cleanly with `PopKeyTable`.

---

## Empirical Metrics and Benchmarks

* **Adoption and commit cadence:** `29,947` GitHub stars (`wezterm/wezterm`, pushed `2026-12-18`; last stable tag `20240203-110809-5046fc22`).
* **Protocol latency and RSS:** Local Unix-domain mux overhead is negligible relative to remote SSH/TLS RTT; exact idle RSS vs. `srx-pty` (`<15 MB`) remains `Unmeasured` inside Sharbh's CI harness.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Spawns shells with host user privileges. Loading untrusted `wezterm.lua` files executes arbitrary Lua 5.4 code with user permissions; exposed `pem_ca`/`pem_private_key` TLS certs risk unauthorized domain attachment.
* **CVEs and advisories:** Clean CVE track record with zero major core rendering CVEs dominating NVD summaries as of `2026-12-20`.
* **Stale stable tag lag (pain point):** Nearly 3 years between stable tag `20240203-...` and active `2026-12-18` `main` commits forces users onto nightly packages for bug fixes and modern protocol support.
* **Large Lua config learning curve (pain point):** Split server-vs-client config semantics confuse operators configuring remote mux domains.
* **No agent-native workflows (pain point):** Omits `OSC 7501` agent attention UI, CoW worktrees, `Cedar` policy gates, and blind verification.

---

## Architectural Trade-offs and Limitations

* **Arbitrary Lua config execution:** Turing-complete Lua 5.4 config creates an untrusted-config RCE hazard if loaded from cloned repositories.
* **Heavy monolithic crate graph:** Full WezTerm pulls large font/rendering/SSH/TLS dependencies unsuitable for embedding verbatim inside `srxd`.
* **Unfrequent stable releases:** Long gap since `20240203` complicates distro packaging and reproducible release pins.
* **No `iroh` P2P traversal:** Remote TCP/TLS domains require manual ports, VPNs, or SSH bastion hosts rather than hole-punched QUIC Multipath.

---

## How Sharbh Surpasses or Uses This

### What Makes WezTerm Effective Today

* Donated `portable-pty` (`MIT`), the premier cross-platform Unix PTY / Windows `ConPTY` crate in pure Rust.
* Validated decoupled mux domains (`Local`/`Unix`/`SSH`/`TLS`) and multi-client graphical attachment years before agentic terminals emerged.

### How Sharbh Outperforms or Uses It

* **`Foundation` reuse of `portable-pty` (`srx-pty`):** Embeds `portable-pty` inside `srx-pty` (`<15 MB` base RSS) with `prepareHandover`, `CMD_FENCED_WRITE`, and lockless socket ownership — without pulling WezTerm's Lua runtime or full GUI stack (`ADR-0002`, `FF-004`).
* **Declarative config over Turing-complete Lua:** Uses strict typed TOML config layers (`ConfigLayer`) rather than executable repo scripts, preventing arbitrary config-load RCE.
* **Zero-config `iroh` P2P instead of manual TLS PKI:** Replaces manual `rcgen` cert files and port forwarding with `iroh` Ed25519 `NodeId` pairing and `srx-relay`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing Turing-complete Lua scripts on config load.
* Multi-year gaps between stable tagged releases.
* Manual TCP/TLS certificate setup for remote terminal attachment.

---

## Primary Sources

* [WezTerm GitHub Repository](https://github.com/wezterm/wezterm)
* [WezTerm Multiplexing Docs](https://wezterm.org/multiplexing.html)
* [WezTerm Change Log](https://wezterm.org/changelog.html)
* [WezTerm Security Advisories](https://github.com/wezterm/wezterm/security/advisories)

---

## Cross-References

* [Alacritty Dossier](../alacritty/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [Zellij Dossier](../zellij/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
