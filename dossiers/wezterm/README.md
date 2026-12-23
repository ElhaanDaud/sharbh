# WezTerm (`wezterm/wezterm`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [wezterm/wezterm](https://github.com/wezterm/wezterm) | [wezterm.org](https://wezterm.org)
* **Access & License:** Open-source, **MIT** *(GitHub classifier reports `NOASSERTION` due to bundled assets/subcrates)*
* **Language / Stack:** **Rust** (`wezterm-mux-server`, `wezterm-term`, `portable-pty`, `wgpu`/OpenGL, **Lua 5.4** config, `rcgen` TLS PKI)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wezterm/wezterm` | SPDX `NOASSERTION` | release `20240203-110809-5046fc22` | stars `30,060` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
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
* **Four isolated mux domains:** Separates `Local`, `Unix` socket, `SSH` remote auto-spawn, and mutual-TLS `TCP` (`pem_ca`, `pem_private_key`) domains under `wezterm.lua`.
* **SSH agent forwarding controls:** Adds `mux_enable_ssh_agent` and `default_ssh_auth_sock` on active nightlies (`pushed 2026-12-18`) for controlled remote auth forwarding.
* **Modal key tables and keyboard copy:** Exposes `ActivateKeyTable`, `PopKeyTable`, `ActivateCopyMode` (`CTRL-SHIFT-X`), and `QuickSelect` badge overlays for mouse-free workflows.
* **Release-tag divergence:** Nearly three years separate the last stable snapshot (`20240203-110809-5046fc22`) from continuous nightly fixes on `main`.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Donated `portable-pty` (`MIT`), the standard pure-Rust Unix PTY / Windows `ConPTY` crate across the ecosystem. | Turing-complete Lua 5.4 config creates an arbitrary RCE hazard if untrusted repo configs load. |
| Pioneered decoupled `wezterm-mux-server` with `Local`, `Unix`, `SSH`, and mutual-TLS `rcgen` PKI domains. | Nearly three-year gap between stable tag `20240203-110809-5046fc22` and `2026-12-18` `main` commits. |
| Native Sixel, Kitty graphics, `OSC 1337`, HarfBuzz shaping, ligatures, `QuickSelect`, and Copy Mode. | Heavy monolithic crate graph (Lua, fonts, TLS, SSH, GUI) unsuitable for embedding verbatim in `srxd`. |
| Strong adoption (`29,947` stars, `MIT` license) and clean CVE history across core rendering. | Manual TCP/TLS cert management lacks hole-punched `iroh` P2P traversal; no `OSC 7501` or `Cedar` rules. |

| Opportunities | Threats |
| :--- | :--- |
| Reuse `portable-pty` (`MIT`) strictly inside `srx-pty` (`<15 MB` base RSS) with zero Lua runtime. | Split server-vs-client `wezterm.lua` semantics confuse operators deploying remote mux domains. |
| Replace manual `rcgen` cert files and bastion ports with zero-config `iroh` Ed25519 `NodeId` pairing. | Multi-year stable tag lag forces distros and enterprises onto unpredictable nightly builds. |
| Swap executable Lua configs for declarative typed TOML `ConfigLayer` immune to config-load RCE. | Newer terminals (`ghostty`, `rex`, Sharbh) deliver faster release cadences and agent-native protocols. |
| Preserve `QuickSelect` badge overlays and keyboard Copy Mode cleanly in `srx-ui` and `srx-tui`. | Exposed `pem_ca` / `pem_private_key` certs risk unauthorized remote mux attachment. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `portable-pty` as a `Foundation` crate inside `srx-pty` (`ADR-0002`, `FF-004`) paired with `prepareHandover` and `CMD_FENCED_WRITE`.
* **WO (Weaknesses + Opportunities):** Replace executable Lua 5.4 configs and manual TLS PKI with typed TOML `ConfigLayer` and zero-config `iroh` QUIC pairing.
* **ST (Strengths + Threats):** Keep Copy Mode, `QuickSelect`, and rich graphics ergonomics while shipping disciplined SemVer releases on `srx`.
* **WT (Weaknesses + Threats):** Never pull WezTerm's monolithic GUI/Lua dependency tree into `srxd` or forward SSH agent sockets unrestrictedly.

## Competitive Positioning and TCO

| Dimension | WezTerm (`20240203` / nightly) | Direct Rivals (`alacritty` / `zellij`) | Sharbh (`srx-pty` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source (GitHub classifier reports `NOASSERTION`); \$0 license. | `alacritty`: `Apache-2.0 OR MIT`. `zellij`: `MIT`. | `MIT` pure-Rust core reusing `portable-pty` only. |
| **Idle Footprint** | `Unmeasured` vs. `srx-pty` (`<15 MB`); full GUI + Lua 5.4 adds overhead over lean PTY daemons. | `alacritty`: minimal OpenGL emulator. `zellij`: resident `wasmtime` server. | `<15 MB` `srx-pty` / `<50 MB` idle `srxd` with zero Lua runtime. |
| **Offline / Air-Gap** | 100% offline locally and over private LAN/SSH/TLS domains. | Both run 100% offline locally. | Full air-gapped local + `iroh` P2P LAN across six surfaces. |
| **Extensibility** | Lua 5.4 (`wezterm.lua`), `mux-startup` hooks, `wezterm cli`, key tables. | `alacritty`: TOML + `msg`. `zellij`: WASM + KDL. | Non-executable TOML `ConfigLayer`, `srx-proto`, `MCP`, and optional `WASI 0.3`. |
| **Governance / License** | `MIT` (`wezterm/wezterm`, `29,947` stars; slow stable tags). | Both actively tagged permissive Rust repos. | `MIT` core with disciplined SemVer release cadence. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Remote Devbox Engineer** | Attach graphical windows to persistent remote `wezterm-mux-server` hosts over SSH or TLS. | Manual `rcgen` certs, port forwarding, and confusing server-vs-client Lua configs. | Low: SSH hosts and mux habits map directly to `iroh` / SSH domains. | Zero-config Ed25519 `iroh` P2P domains + crash-surviving `srx-pty`. |
| **Keyboard Power User** | Copy paths/errors fast (`QuickSelect` / Copy Mode) and run modal key tables with ligatures. | Nearly three-year stable tag lag forces nightly installs for Windows/SSH fixes. | Medium: custom `wezterm.lua` scripts must rewrite to declarative config. | Native Copy Mode, `QuickSelect`, ligatures, and safe TOML `ConfigLayer`. |
| **Rust Terminal Author** | Spawn Unix PTYs and Windows `ConPTY` reliably from one cross-platform pure-Rust crate. | Must wrap lifecycle, write fencing, and handover separately above raw PTYs. | Low: `portable-pty` embeds directly behind Sharbh's PTY trait. | Hardened `srx-pty` adding `prepareHandover`, `CMD_FENCED_WRITE`, and `OSC 7501`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in WezTerm | Current Mitigation (`20240203` / nightly) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Attacker steals `pem_ca` / `pem_private_key` to impersonate or attach to TLS mux server. | Mutual TLS PKI generated via `rcgen` (`pem_ca`, `pem_private_key`). | Mutual Ed25519 `iroh` `NodeId` pairing stored in OS keychain with rotation support. |
| **Tampering** | Untrusted cloned repo or copied snippet injects arbitrary Lua 5.4 code in `wezterm.lua`. | Relies on user trust; Lua config executes with full user privileges. | Strictly non-executable declarative TOML `ConfigLayer` (zero config-load RCE). |
| **Repudiation** | Remote `wezterm cli` text injections or mux actions run without tamper-evident logs. | No built-in signed session audit ledger. | Hash-chained `srx-audit` WAL binding client `NodeId`, commands, and `OTLP` spans. |
| **Information Disclosure** | Overly broad `mux_enable_ssh_agent` forwarding exposes host SSH keys to remote shells. | Explicit nightly options (`mux_enable_ssh_agent`, `default_ssh_auth_sock`). | Deny SSH agent forwarding by default; gate explicit requests via `Cedar`. |
| **Denial of Service** | Unbounded mux buffers or stalled remote TCP/TLS streams degrade multi-client attachment. | Async custom binary mux protocol across domains. | Bounded backpressure ring buffers and QUIC multipath recovery via `iroh`. |
| **Elevation of Privilege** | Executable `wezterm.lua` or unsandboxed shell runs arbitrary commands under host UID. | None; Lua config and child shells share host privileges. | Zero Lua execution + `Tier2OsSandbox` (`Landlock`/`Seatbelt`) on agent shells. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Malicious `wezterm.lua` executes arbitrary code** | Critical | Low | Host files and credentials compromised on config load. | Unexpected child process spawned during terminal start. | Use declarative non-executable TOML `ConfigLayer` in Sharbh. |
| **Stale stable tag leaves bug unpatched for years** | Medium | High | Distro packages miss Windows TLS and SSH fixes. | Package version lags `main` commits since `20240203`. | Ship regular SemVer releases backed by automated CI packaging. |
| **TLS cert exposure enables remote mux attach** | Critical | Low | Attacker gains interactive shell on remote devbox. | Unexpected attached mux client or auth log alert. | Revoke certs; replace manual PKI with keychain-backed `iroh` Ed25519 keys. |
| **Forwarded SSH agent abused on compromised host** | High | Medium | Attacker authenticates to Git/infra hosts via forwarded socket. | Unexpected SSH sign requests on local agent. | Disable agent forwarding by default; require per-host `Cedar` opt-in. |
| **Server-vs-client Lua split misconfigures emulation** | Low | High | Wrong fonts, colors, or keytables on remote domain. | Inconsistent terminal behavior between local and remote tabs. | Unify single typed TOML schema with explicit `srx config inspect`. |
| **Firewall blocks raw TCP/TLS mux domain** | Medium | High | Remote attachment fails outside VPN or SSH bastion. | Connection timeout on configured TLS port. | Use hole-punched `iroh` QUIC P2P + optional encrypted `srx-relay`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Remote devbox engineers, keyboard-first power users, and Rust terminal authors embedding `portable-pty`. Suits Linux, macOS, FreeBSD, and Windows operators running decoupled mux servers over SSH or mutual-TLS PKI. |
| **Positioning & Messaging** | Positions WezTerm as a cross-platform GPU terminal and multiplexer unifying `Local`, `Unix`, `SSH`, and `TLS` domains under Lua 5.4. Highlights Sixel, Kitty graphics, HarfBuzz ligatures, Copy Mode, and `QuickSelect` ergonomics. |
| **Distribution & Acquisition Channels** | Supported by `29,973` GitHub stars (`wezterm/wezterm`, last stable tag `20240203-110809-5046fc22`), `wezterm.org`, and nightly builds (`pushed 2026-12-21`). Crates.io distribution of `portable-pty` drives broad Rust ecosystem adoption. |
| **Pricing, Packaging & Monetization** | Entire project ships free under `MIT` (GitHub classifier reports `NOASSERTION` due to bundled assets/subcrates). No commercial tier, hosted relay, or paid support plan is disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Individual developers install WezTerm for graphics and ligatures, then adopt `wezterm-mux-server` and `wezterm.lua` (`mux-startup` hooks) for remote persistence. Rust authors adopt `portable-pty` independently for Unix PTY and Windows `ConPTY` spawning. |
| **Ecosystem, Partnerships & Moats** | `portable-pty` became the de facto Rust PTY abstraction (adopted by `opencode-pty` and Sharbh `srx-pty`). Custom Lua 5.4 key tables (`ActivateKeyTable`, `PopKeyTable`) and `wezterm cli` workflows lock in power-user configurations. |
| **Retention, Expansion & Risks** | Clean rendering CVE history and multi-domain remote mux preserve loyalty. Three-year stable tag lag, Lua 5.4 config RCE risk, manual `rcgen` certs, and missing `Cedar` policies hinder adoption. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Adopt `portable-pty` (`MIT`) as a trusted `Foundation` crate strictly inside `srx-pty` (`<15 MB` base RSS target, `ADR-0002`, `FF-004`) with clear upstream attribution. Exclude WezTerm's Lua 5.4 runtime, font stack, and GUI monolith from `srxd`.
* **Fork/fallback hedge & supply-chain governance:** Wrap `portable-pty` behind Sharbh's internal PTY trait so fixes, `prepareHandover`, and `CMD_FENCED_WRITE` stay cleanly isolated from upstream lag. Track `NOASSERTION` subcrate boundaries strictly via `cargo-deny` allowlists.
* **Boundary messaging:** Sharbh wraps `portable-pty` rather than forking prematurely to stay aligned with cross-platform Unix PTY and Windows `ConPTY` fixes. Above that layer, Sharbh replaces executable `wezterm.lua` and manual `rcgen` TLS PKI with typed TOML `ConfigLayer` and zero-config `iroh` P2P domains under `MIT`.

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
